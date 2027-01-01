//! Function-local machine compilation, with coordinator-owned Object publication.
use super::checked_entry::resources::{self, FunctionFacts, ResourceModule};
use super::{
    function_unit::{MachineFunction, ReadyFunction},
    object::DirectRuntimeCalls,
};
use crate::native_artifact::{NativeCompileError, compiler::backend};
use cranelift_codegen::{
    Context,
    control::ControlPlane,
    ir::Signature,
    isa::{OwnedTargetIsa, TargetIsa},
};
use cranelift_module::{
    DataDescription, DataId, FuncId, Linkage, Module, ModuleDeclarations, ModuleReloc, ModuleResult,
};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::JoinHandle;

type Job = Box<dyn FnOnce(&dyn TargetIsa) + Send>;

pub(super) struct Pool {
    isa: OwnedTargetIsa,
    queue: Option<mpsc::SyncSender<Job>>,
    workers: Vec<JoinHandle<()>>,
    submitted: std::cell::Cell<usize>,
    cleanup_submitted: std::cell::Cell<usize>,
    direct_runtime_calls: DirectRuntimeCalls,
    log_jobs: bool,
    pub(super) checked: bool,
}

pub(super) struct Ticket<T>(mpsc::Receiver<Result<T, NativeCompileError>>);

impl Pool {
    pub(super) fn new(
        isa: OwnedTargetIsa,
        count: usize,
        direct_runtime_calls: DirectRuntimeCalls,
        log_jobs: bool,
    ) -> Result<Self, NativeCompileError> {
        assert!(count > 0);
        let (queue, jobs) = mpsc::sync_channel::<Job>(count);
        let jobs = Arc::new(Mutex::new(jobs));
        let mut pool = Self {
            isa,
            queue: Some(queue),
            workers: Vec::new(),
            submitted: std::cell::Cell::new(0),
            cleanup_submitted: std::cell::Cell::new(0),
            direct_runtime_calls,
            log_jobs,
            checked: false,
        };
        for index in 0..count {
            let jobs = jobs.clone();
            let isa = pool.isa.clone();
            let worker = std::thread::Builder::new()
                .name(format!("mech-compile-{index}"))
                .spawn(move || {
                    loop {
                        let next = { jobs.lock().unwrap().recv() };
                        let Ok(job) = next else { break };
                        job(isa.as_ref());
                    }
                })
                .map_err(backend)?;
            pool.workers.push(worker);
        }
        Ok(pool)
    }

    pub(super) fn submit(
        &self,
        ready: ReadyFunction,
    ) -> Result<Ticket<MachineFunction>, NativeCompileError> {
        let checked = self.checked;
        self.enqueue(move |isa| ready.compile(isa, checked))
    }

    pub(super) fn submit_work<T: Send + 'static>(
        &self,
        work: impl FnOnce(&dyn TargetIsa) -> Result<T, NativeCompileError> + Send + 'static,
    ) -> Result<Ticket<T>, NativeCompileError> {
        let ticket = self.enqueue(work)?;
        self.cleanup_submitted.set(self.cleanup_submitted.get() + 1);
        Ok(ticket)
    }

    fn enqueue<T: Send + 'static>(
        &self,
        work: impl FnOnce(&dyn TargetIsa) -> Result<T, NativeCompileError> + Send + 'static,
    ) -> Result<Ticket<T>, NativeCompileError> {
        let (reply, result) = mpsc::sync_channel(1);
        self.queue
            .as_ref()
            .unwrap()
            .send(Box::new(move |isa| {
                let _ = reply.send(work(isa));
            }))
            .map_err(backend)?;
        self.submitted.set(self.submitted.get() + 1);
        Ok(Ticket(result))
    }

    pub(super) fn record<M: ResourceModule>(
        &self,
        module: &M,
    ) -> Result<RecordedModule, NativeCompileError> {
        let mut recorded = RecordedModule::new(
            module.declarations(),
            self.isa.clone(),
            self.direct_runtime_calls,
        )
        .map_err(backend)?;
        recorded.checked = self.checked;
        recorded.production_scopes = module.tracks_production_scopes();
        recorded.production_sites = module.production_sites().cloned();
        Ok(recorded)
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use cranelift_codegen::{
        cursor::{Cursor, FuncCursor},
        ir::{AbiParam, ExtFuncData, ExternalName, InstBuilder, LibCall, types},
        settings::{self, Configurable},
    };
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
    use cranelift_module::default_libcall_names;
    use cranelift_object::{ObjectBuilder, ObjectModule};

    #[test]
    fn recorded_definition_publishes_only_the_summary_with_its_selected_evidence() {
        let mut flags = settings::builder();
        flags.set("preserve_frame_pointers", "true").unwrap();
        flags.set("unwind_info", "true").unwrap();
        let isa = cranelift_native::builder().unwrap().finish(settings::Flags::new(flags)).unwrap();
        let module = ObjectModule::new(
            ObjectBuilder::new(isa.clone(), "checked_jobs", default_libcall_names()).unwrap(),
        );
        let mut pool = Pool::new(isa, 1, DirectRuntimeCalls::default(), false).unwrap();
        pool.checked = true;
        let mut recorded = pool.record(&module).unwrap();
        for stale in [false, true] {
            let context = body(&mut recorded, false);
            let id = recorded.declare_anonymous_function(&context.func.signature).unwrap();
            let entry = context.func.layout.entry_block().unwrap();
            // The same acyclic body is valid by itself. An invented loop
            // must leave a single refusal, never a provisional acceptance.
            let loops = stale.then(|| resources::LoopAnchor {
                source: 7,
                header: entry,
                latch: context.func.layout.last_inst(entry).unwrap(),
                segment: false,
                fixed_visits: None,
            }).into_iter().collect();
            ReadyFunction::new(id, context).with_loops(loops).define(&mut recorded).unwrap();
            let summaries = recorded.events.iter().filter_map(|event| match event {
                Event::Summary(function, result) if *function == id => {
                    if !stale && let Err(error) = result {
                        panic!("valid function was refused: {error:?}");
                    }
                    Some(result.is_err())
                }
                _ => None,
            }).collect::<Vec<_>>();
            assert_eq!(summaries, [stale]);
        }
    }

    #[test]
    fn recorded_numeric_alternatives_inherit_production_scope_tracking() {
        use super::super::{object::PreparedObject, profile_inputs::SelectedProfiles};
        use crate::native_artifact::codegen::compilation_inputs::CompilationInputs;
        let (object, isa) = module();
        let inputs = CompilationInputs::capture(std::iter::empty());
        let profiles = SelectedProfiles::new();
        let mut object = PreparedObject::new(object, &inputs, &profiles);
        let pool = Pool::new(isa, 1, DirectRuntimeCalls::default(), false).unwrap();
        assert!(!pool.record(&object).unwrap().tracks_production_scopes());
        object.prepare_production_scopes();
        assert!(!pool.record(&object).unwrap().tracks_production_scopes());
        object.enable_checked_resources();
        object.prepare_production_scopes();
        assert!(pool.record(&object).unwrap().tracks_production_scopes());
    }

    pub(in crate::native_artifact::program::compact) fn module() -> (ObjectModule, OwnedTargetIsa) {
        let mut flags = settings::builder();
        for (key, value) in [("opt_level", "speed"), ("is_pic", "true")] {
            flags.set(key, value).unwrap();
        }
        let isa = cranelift_native::builder()
            .unwrap()
            .finish(settings::Flags::new(flags))
            .unwrap();
        let module = ObjectModule::new(
            ObjectBuilder::new(
                isa.clone(),
                "ordered_compiler_jobs",
                default_libcall_names(),
            )
            .unwrap(),
        );
        (module, isa)
    }

    fn signature<M: Module>(module: &M) -> Signature {
        let mut signature = module.make_signature();
        signature.params.push(AbiParam::new(types::I64));
        signature.returns.push(AbiParam::new(types::I64));
        signature
    }

    pub(in crate::native_artifact::program::compact) fn body<M: Module>(
        module: &mut M,
        libcall: bool,
    ) -> Context {
        let mut context = module.make_context();
        context.func.signature = signature(module);
        let mut scratch = FunctionBuilderContext::new();
        let mut builder = FunctionBuilder::new(&mut context.func, &mut scratch);
        let entry = builder.create_block();
        builder.append_block_params_for_function_params(entry);
        builder.switch_to_block(entry);
        let input = builder.block_params(entry)[0];
        if libcall {
            let mut signature = module.make_signature();
            signature.params = vec![
                AbiParam::new(types::I64),
                AbiParam::new(types::I32),
                AbiParam::new(types::I64),
            ];
            signature.returns.push(AbiParam::new(types::I64));
            let signature = builder.func.import_signature(signature);
            let function = builder.func.import_function(ExtFuncData {
                name: ExternalName::LibCall(LibCall::Memset),
                signature,
                colocated: false,
                patchable: false,
            });
            let zero = builder.ins().iconst(types::I32, 0);
            let length = builder.ins().iconst(types::I64, 8);
            builder.ins().call(function, &[input, zero, length]);
        }
        let result = builder.ins().iadd_imm(input, 1);
        builder.ins().return_(&[result]);
        builder.seal_all_blocks();
        builder.finalize();
        context
    }

    fn later<M: Module>(module: &mut M) -> (FuncId, Context) {
        let signature = signature(module);
        let second = module
            .declare_function("second", Linkage::Local, &signature)
            .unwrap();
        // Repeat/merge declarations, anonymous IDs and interleaved data must
        // replay exactly, including a data relocation to a later function.
        assert_eq!(
            module
                .declare_function("second", Linkage::Local, &signature)
                .unwrap(),
            second
        );
        let table = module
            .declare_data("table", Linkage::Local, false, false)
            .unwrap();
        let anonymous = module.declare_anonymous_data(false, false).unwrap();
        let nested = module.declare_anonymous_function(&signature).unwrap();
        let mut data = DataDescription::new();
        data.define(vec![0; 8].into_boxed_slice());
        let function = module.declare_func_in_data(second, &mut data);
        data.write_function_addr(0, function);
        module.define_data(table, &data).unwrap();
        let mut zero = DataDescription::new();
        zero.define_zeroinit(16);
        module.define_data(anonymous, &zero).unwrap();
        let mut nested_body = body(module, false);
        module.define_function(nested, &mut nested_body).unwrap();
        let mut context = body(module, false);
        let call = module.declare_func_in_func(nested, &mut context.func);
        let address = module.declare_data_in_func(table, &mut context.func);
        let entry = context.func.layout.entry_block().unwrap();
        let mut cursor = FuncCursor::new(&mut context.func).at_first_inst(entry);
        let address = cursor.ins().global_value(types::I64, address);
        cursor.ins().call(call, &[address]);
        (second, context)
    }

    fn image(count: usize, reverse_submission: bool) -> Vec<u8> {
        let (mut module, isa) = module();
        let signature = signature(&module);
        let first = module
            .declare_function("first", Linkage::Export, &signature)
            .unwrap();
        let mut first_body = body(&mut module, true);
        if count == 0 {
            module.define_function(first, &mut first_body).unwrap();
            let (second, mut context) = later(&mut module);
            module.define_function(second, &mut context).unwrap();
        } else {
            let pool = Pool::new(isa, count, DirectRuntimeCalls::default(), false).unwrap();
            let mut recorded = pool.record(&module).unwrap();
            let (second, context) = later(&mut recorded);
            let mut first_ready = ReadyFunction::new(first, first_body);
            let mut second_ready = ReadyFunction::new(second, context);
            let first_released = first_ready.observe_ir_drop();
            let second_released = second_ready.observe_ir_drop();
            let (first_job, second_job) = if reverse_submission {
                let second_job = pool.submit(second_ready).unwrap();
                (pool.submit(first_ready).unwrap(), second_job)
            } else {
                let first_job = pool.submit(first_ready).unwrap();
                (first_job, pool.submit(second_ready).unwrap())
            };
            // Both tickets still exist here. A ticket retaining its context
            // would keep the actual owner's sender connected.
            for released in [first_released, second_released] {
                assert_eq!(
                    released.recv_timeout(std::time::Duration::from_secs(10)),
                    Err(mpsc::RecvTimeoutError::Disconnected),
                );
            }
            let first_machine = first_job.wait().unwrap();
            let second_machine = second_job.wait().unwrap();
            assert_eq!(first_machine.function(), first);
            assert_eq!(second_machine.function(), second);
            assert_eq!(first_machine.signature(), &signature);
            assert!(second_machine.code().buffer.alignment.is_power_of_two());
            assert!(!first_machine.relocations().is_empty());
            assert!(second_machine.relocations().len() >= 2);

            first_machine.publish(&mut module).unwrap();
            recorded.replay(&mut module).unwrap();
            second_machine.publish(&mut module).unwrap();
        }
        module.finish().emit().unwrap()
    }

    #[test]
    fn workers_replay_every_object_event_in_original_order() {
        let baseline = image(0, false);
        for count in [1, 2, 4] {
            for reverse in [false, true] {
                for _ in 0..4 {
                    assert_eq!(image(count, reverse), baseline);
                }
            }
        }
    }

    #[test]
    fn earlier_publication_error_precedes_invalid_later_data() {
        let (mut module, isa) = module();
        let signature = signature(&module);
        let first = module
            .declare_function("imported", Linkage::Import, &signature)
            .unwrap();
        let mut context = body(&mut module, false);
        let expected = module
            .define_function(first, &mut context)
            .unwrap_err()
            .to_string();
        let pool = Pool::new(isa, 2, DirectRuntimeCalls::default(), false).unwrap();
        let first_job = pool
            .submit(ReadyFunction::new(first, body(&mut module, false)))
            .unwrap();
        let mut recorded = pool.record(&module).unwrap();
        let data = recorded.declare_anonymous_data(false, false).unwrap();
        // Publishing this uninitialized description would panic. The earlier
        // original module error must return before later events are replayed.
        recorded.define_data(data, &DataDescription::new()).unwrap();
        let machine = first_job.wait().unwrap();
        assert_eq!(
            machine.publish(&mut module).err().unwrap(),
            backend(expected)
        );
    }

    fn cleaned_image(count: usize) -> (Vec<u8>, serde_json::Value) {
        use crate::native_artifact::{
            codegen::{
                options::{CompilationControls, OptimizationOptions},
                route_work::RouteWorkCollector,
            },
            program::codegen::cfg_cleanup::{RouteCleanup, RouteSequence},
        };
        let (mut module, isa) = module();
        let signature = signature(&module);
        let function = module
            .declare_function("cleaned", Linkage::Export, &signature)
            .unwrap();
        let mut context = module.make_context();
        context.func.signature = signature;
        let mut scratch = FunctionBuilderContext::new();
        {
            let mut b = FunctionBuilder::new(&mut context.func, &mut scratch);
            let entry = b.create_block();
            let selected = b.create_block();
            let other = b.create_block();
            b.append_block_params_for_function_params(entry);
            b.append_block_param(selected, types::I64);
            b.switch_to_block(entry);
            let input = b.block_params(entry)[0];
            let one = b.ins().iconst(types::I8, 1);
            b.ins().brif(one, selected, &[input.into()], other, &[]);
            b.switch_to_block(selected);
            let value = b.block_params(selected)[0];
            let result = b.ins().iadd_imm(value, 1);
            b.ins().return_(&[result]);
            b.switch_to_block(other);
            let result = b.ins().iconst(types::I64, 99);
            b.ins().return_(&[result]);
            b.seal_all_blocks();
            b.finalize();
        }
        fn clean(
            context: &mut Context,
            isa: &dyn TargetIsa,
            controls: &CompilationControls,
        ) -> Result<String, NativeCompileError> {
            RouteSequence::new(controls, context, isa, RouteCleanup::Ordered).thread_loops()?;
            context.compute_cfg();
            context.compute_domtree();
            context.remove_constant_phis(isa).map_err(backend)?;
            context.verify(isa).map_err(backend)?;
            Ok(context.func.display().to_string())
        }
        let mut reference = Context::for_function(context.func.clone());
        let expected = clean(
            &mut reference,
            isa.as_ref(),
            &CompilationControls::new(OptimizationOptions::default()),
        )
        .unwrap();
        let work = RouteWorkCollector::new();
        let controls = CompilationControls::new(OptimizationOptions::default())
            .with_route_recorder(Some(work.register("cleaned")));
        if count == 0 {
            clean(&mut context, isa.as_ref(), &controls).unwrap();
            drop(controls);
            module.define_function(function, &mut context).unwrap();
        } else {
            let pool = Pool::new(isa, count, DirectRuntimeCalls::default(), false).unwrap();
            let ticket = pool
                .submit_work(move |isa| {
                    let ir = clean(&mut context, isa, &controls)?;
                    let machine = ReadyFunction::new(function, context).compile(isa, false)?;
                    Ok((machine, ir))
                })
                .unwrap();
            let (machine, actual) = ticket.wait().unwrap();
            assert_eq!(actual, expected);
            machine.publish(&mut module).unwrap();
        }
        (module.finish().emit().unwrap(), work.json())
    }

    #[test]
    fn owned_cleanup_and_machine_jobs_match_coordinator_ir_and_object() {
        let expected = cleaned_image(0);
        assert_eq!(expected.1["totals"]["loop_searches"], 1);
        for count in [1, 2, 4] {
            for _ in 0..4 {
                assert_eq!(cleaned_image(count), expected);
            }
        }
    }

    #[test]
    fn typed_cleanup_errors_remain_ordered_by_their_tickets() {
        use crate::native_artifact::codegen::route_work::RouteWorkCollector;
        let (_, isa) = module();
        let pool = Pool::new(isa, 2, DirectRuntimeCalls::default(), false).unwrap();
        let work = RouteWorkCollector::new();
        let first_work = work.register("earlier cleanup");
        let second_work = work.register("later cleanup");
        let (complete, later_finished) = std::sync::mpsc::channel();
        let first = pool
            .submit_work::<()>(move |_| {
                later_finished.recv().unwrap();
                first_work.record(|work| work.loop_searches += 1);
                Err(backend("earlier cleanup"))
            })
            .unwrap();
        let second = pool
            .submit_work::<()>(move |_| {
                second_work.record(|work| work.identity_searches += 2);
                drop(second_work);
                complete.send(()).unwrap();
                Err(backend("later cleanup"))
            })
            .unwrap();
        assert_eq!(first.wait().unwrap_err(), backend("earlier cleanup"));
        assert_eq!(second.wait().unwrap_err(), backend("later cleanup"));
        drop(pool);
        let report = work.json();
        assert_eq!(report["units"][0]["symbol"], "earlier cleanup");
        assert_eq!(report["units"][1]["symbol"], "later cleanup");
        assert_eq!(report["totals"]["loop_searches"], 1);
        assert_eq!(report["totals"]["identity_searches"], 2);
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        if self.log_jobs {
            eprintln!(
                "compact-compile-jobs: workers={} submitted={} cleanup={}",
                self.workers.len(),
                self.submitted.get(),
                self.cleanup_submitted.get()
            );
        }
        self.queue.take();
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
    }
}

impl<T> Ticket<T> {
    pub(super) fn wait(self) -> Result<T, NativeCompileError> {
        self.0.recv().map_err(backend)?
    }
}

enum Event {
    Function(FuncId, String, Linkage, Signature),
    AnonymousFunction(FuncId, Signature),
    Data(DataId, String, Linkage, bool, bool),
    AnonymousData(DataId, bool, bool),
    DefineFunction(FuncId, u64, Vec<u8>, Vec<ModuleReloc>),
    DefineData(DataId, DataDescription),
    Frame(FuncId, Result<u64, NativeCompileError>),
    Activation(FuncId, super::super::footprint::Activation),
    Summary(FuncId, Result<FunctionFacts, NativeCompileError>),
}

/// Prepare a later variant without publishing any events ahead of an earlier
/// function. Local IDs mirror the coordinator's declarations; replay checks them.
pub(super) struct RecordedModule {
    checked: bool,
    production_scopes: bool,
    production_sites: Option<std::sync::Arc<super::checked_entry::provenance::LoopSites>>,
    isa: OwnedTargetIsa,
    declarations: ModuleDeclarations,
    events: Vec<Event>,
    direct_runtime_calls: DirectRuntimeCalls,
}

impl RecordedModule {
    fn new(
        source: &ModuleDeclarations,
        isa: OwnedTargetIsa,
        direct_runtime_calls: DirectRuntimeCalls,
    ) -> ModuleResult<Self> {
        let mut declarations = ModuleDeclarations::default();
        for (expected, declaration) in source.get_functions() {
            let actual = if let Some(name) = &declaration.name {
                declarations
                    .declare_function(name, declaration.linkage, &declaration.signature)?
                    .0
            } else {
                declarations.declare_anonymous_function(&declaration.signature)?
            };
            assert_eq!(actual, expected);
        }
        for (expected, declaration) in source.get_data_objects() {
            let actual = if let Some(name) = &declaration.name {
                declarations
                    .declare_data(
                        name,
                        declaration.linkage,
                        declaration.writable,
                        declaration.tls,
                    )?
                    .0
            } else {
                declarations.declare_anonymous_data(declaration.writable, declaration.tls)?
            };
            assert_eq!(actual, expected);
        }
        Ok(Self {
            isa,
            declarations,
            events: Vec::new(),
            checked: false,
            production_scopes: false,
            production_sites: None,
            direct_runtime_calls,
        })
    }

    pub(super) fn replay<M: ResourceModule>(
        self,
        module: &mut M,
    ) -> Result<(), NativeCompileError> {
        for event in self.events {
            match event {
                Event::Function(expected, name, linkage, signature) => {
                    let actual = module
                        .declare_function(&name, linkage, &signature)
                        .map_err(backend)?;
                    assert_eq!(actual, expected);
                }
                Event::AnonymousFunction(expected, signature) => {
                    let actual = module
                        .declare_anonymous_function(&signature)
                        .map_err(backend)?;
                    assert_eq!(actual, expected);
                }
                Event::Data(expected, name, linkage, writable, tls) => {
                    let actual = module
                        .declare_data(&name, linkage, writable, tls)
                        .map_err(backend)?;
                    assert_eq!(actual, expected);
                }
                Event::AnonymousData(expected, writable, tls) => {
                    let actual = module
                        .declare_anonymous_data(writable, tls)
                        .map_err(backend)?;
                    assert_eq!(actual, expected);
                }
                Event::DefineFunction(id, alignment, bytes, relocs) => {
                    module
                        .define_function_bytes(id, alignment, &bytes, &relocs)
                        .map_err(backend)?;
                }
                Event::Frame(id, frame) => module.published_frame(id, frame),
                Event::Activation(id, activation) => module.published_activation(id, activation)?,
                Event::Summary(id, facts) => module.published_summary(id, facts),
                Event::DefineData(id, description) => {
                    module.define_data(id, &description).map_err(backend)?;
                }
            }
        }
        Ok(())
    }
}

impl ResourceModule for RecordedModule {
    fn checked_resources(&self) -> bool {
        self.checked
    }
    fn tracks_production_scopes(&self) -> bool {
        self.production_scopes
    }
    fn production_sites(&self) -> Option<&std::sync::Arc<super::checked_entry::provenance::LoopSites>> {
        self.production_sites.as_ref()
    }
    fn published_frame(&mut self, id: FuncId, frame: Result<u64, NativeCompileError>) {
        self.events.push(Event::Frame(id, frame));
    }
    fn published_activation(
        &mut self,
        id: FuncId,
        activation: super::super::footprint::Activation,
    ) -> Result<(), NativeCompileError> {
        self.events.push(Event::Activation(id, activation));
        Ok(())
    }
    fn published_summary(&mut self, id: FuncId, s: Result<FunctionFacts, NativeCompileError>) {
        self.events.push(Event::Summary(id, s));
    }

    fn define_selected(
        &mut self,
        id: FuncId,
        context: &mut Context,
        control: &mut ControlPlane,
        bindings: resources::SelectedBindings<'_>,
    ) -> ModuleResult<()> {
        let code = context.compile(self.isa.as_ref(), control)?;
        let alignment = code.buffer.alignment as u64;
        let frame = crate::native_artifact::compiler::compiled_stack_bytes(&code.buffer);
        let relocs = context
            .compiled_code()
            .unwrap()
            .buffer
            .relocs()
            .iter()
            .map(|reloc| ModuleReloc::from_mach_reloc(reloc, &context.func, id))
            .collect::<Vec<_>>();
        if self.checked {
            let facts = resources::summarize_with_bindings(
                context, id, &relocs, bindings, Some(&self.declarations),
            );
            self.published_summary(id, facts);
        }
        let bytes = context.compiled_code().unwrap().buffer.data().to_vec();
        self.events
            .push(Event::DefineFunction(id, alignment, bytes, relocs));
        self.published_frame(id, frame);
        Ok(())
    }
}
impl Module for RecordedModule {
    fn declare_func_in_func(
        &mut self,
        id: FuncId,
        f: &mut cranelift_codegen::ir::Function,
    ) -> cranelift_codegen::ir::FuncRef {
        self.direct_runtime_calls
            .declare_in(&self.declarations, id, f)
    }

    fn isa(&self) -> &dyn cranelift_codegen::isa::TargetIsa {
        self.isa.as_ref()
    }
    fn declarations(&self) -> &ModuleDeclarations {
        &self.declarations
    }

    fn declare_function(
        &mut self,
        name: &str,
        linkage: Linkage,
        signature: &Signature,
    ) -> ModuleResult<FuncId> {
        let id = self
            .declarations
            .declare_function(name, linkage, signature)?
            .0;
        self.events.push(Event::Function(
            id,
            name.to_owned(),
            linkage,
            signature.clone(),
        ));
        Ok(id)
    }
    fn declare_anonymous_function(&mut self, signature: &Signature) -> ModuleResult<FuncId> {
        let id = self.declarations.declare_anonymous_function(signature)?;
        self.events
            .push(Event::AnonymousFunction(id, signature.clone()));
        Ok(id)
    }
    fn declare_data(
        &mut self,
        name: &str,
        linkage: Linkage,
        writable: bool,
        tls: bool,
    ) -> ModuleResult<DataId> {
        let id = self
            .declarations
            .declare_data(name, linkage, writable, tls)?
            .0;
        self.events
            .push(Event::Data(id, name.to_owned(), linkage, writable, tls));
        Ok(id)
    }
    fn declare_anonymous_data(&mut self, writable: bool, tls: bool) -> ModuleResult<DataId> {
        let id = self.declarations.declare_anonymous_data(writable, tls)?;
        self.events.push(Event::AnonymousData(id, writable, tls));
        Ok(id)
    }
    fn define_function_with_control_plane(
        &mut self,
        id: FuncId,
        context: &mut Context,
        control: &mut ControlPlane,
    ) -> ModuleResult<()> {
        self.define_selected(id, context, control, Default::default())
    }

    fn define_function_bytes(
        &mut self,
        id: FuncId,
        alignment: u64,
        bytes: &[u8],
        relocs: &[ModuleReloc],
    ) -> ModuleResult<()> {
        self.events.push(Event::DefineFunction(
            id,
            alignment,
            bytes.to_vec(),
            relocs.to_vec(),
        ));
        Ok(())
    }
    fn define_data(&mut self, id: DataId, description: &DataDescription) -> ModuleResult<()> {
        self.events.push(Event::DefineData(id, description.clone()));
        Ok(())
    }
}
