use cranelift_codegen::{Context,settings::{self,Configurable},ir::{types,InstBuilder,AbiParam,MemFlags,condcodes::IntCC}};
use cranelift_frontend::{FunctionBuilder,FunctionBuilderContext};
fn main(){
for mode in 5..6 {
 let mut opts=settings::builder();
 opts.set("opt_level","speed").unwrap();
 opts.set("is_pic","true").unwrap();
 let isa=cranelift_native::builder().unwrap().finish(settings::Flags::new(opts)).unwrap();
 let mut c=Context::new();
 c.func.signature.call_conv=isa.default_call_conv();
 c.func.signature.params.push(AbiParam::new(types::I64));
 c.func.signature.returns.push(AbiParam::new(types::I64));
 let mut bc=FunctionBuilderContext::new();
 let mut b=FunctionBuilder::new(&mut c.func,&mut bc);
 let entry=b.create_block();let fail=b.create_block();let yes=b.create_block();
 b.append_block_params_for_function_params(entry);b.switch_to_block(entry);
 let ptr=b.block_params(entry)[0];
 let pos=b.ins().load(types::I64,MemFlags::new(),ptr,0);
 let one=b.ins().iconst(types::I64,1);
 let next=match mode{
  0=>{let good=b.ins().icmp_imm(IntCC::NotEqual,pos,-1);
      b.ins().brif(good,yes,&[],fail,&[]);b.switch_to_block(yes); b.ins().iadd(pos,one)}
  1=>{let next=b.ins().iadd(pos,one);b.ins().brif(next,yes,&[],fail,&[]);b.switch_to_block(yes);next}
  2=>{let (next,wrapped)=b.ins().uadd_overflow(pos,one);b.ins().brif(wrapped,fail,&[],yes,&[]);b.switch_to_block(yes);next}
  3=>{let next=b.ins().iadd(pos,one);let value=b.append_block_param(yes,types::I64);b.ins().brif(next,yes,&[next.into()],fail,&[]);b.switch_to_block(yes);value}
  _=>{let next=b.ins().iadd(pos,one);b.ins().store(MemFlags::new(),next,ptr,0);let undo=b.create_block(); b.set_cold_block(undo);b.ins().brif(next,yes,&[],undo,&[]);b.switch_to_block(undo);let previous=b.ins().iconst(types::I64,-1);b.ins().store(MemFlags::new(),previous,ptr,0);b.ins().jump(fail,&[]);b.switch_to_block(yes);next}
 };
 let _ = next;
 b.ins().return_(&[one]);b.switch_to_block(fail);let zero=b.ins().iconst(types::I64,0);b.ins().return_(&[zero]);
 b.seal_all_blocks();b.finalize();
 let code=c.compile(&*isa,&mut Default::default()).unwrap();
 for word in code.code_buffer().chunks_exact(4) {println!("{:#x} {:#x} {:#x} {:#x}",word[0],word[1],word[2],word[3]);}
}
}
