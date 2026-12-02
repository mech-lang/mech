const BATCH_N:usize=128;
include!("diag_ports.rs");
unsafe extern "C" {
    fn gemm_diag_strict(a:*const f64,b:*const f64,c:*mut f64,alpha:f64,beta:f64);
    fn gemm_diag_clock()->u64;
}
fn batch(order:&str){
    if order=="clock"{
        for clock in ["rust","c"]{
            let mut times=[0u64;4096]; let t=Instant::now();
            for v in &mut times{
                let (a,b)=if clock=="rust"{
                    let a=Instant::now(); let b=Instant::now();
                    (a.duration_since(t).as_nanos() as u64,b.duration_since(t).as_nanos() as u64)
                }else{unsafe{(gemm_diag_clock(),gemm_diag_clock())}};
                *v=b-a;
            }
            let mut hist=std::collections::BTreeMap::new();
            for dt in times{*hist.entry(dt).or_insert(0u32)+=1;}
            println!("clock {} {:?}",clock,hist);
        }
        return;
    }
    let inputs=Bindings::new(); let n=EXPECTED.len();
    let mut bank=vec![std::mem::MaybeUninit::new(0u64);n*BATCH_N];
    let mut bound=compact_runtime::WorkspaceRequirements::default();
    bound.require_f64_matrix(1,n).unwrap();
    whole("warm",&inputs,EXPECTED,false);
    for mode in order.split(','){
        for measured in [false,true]{
            for span in bank.chunks_exact_mut(n){
                for (target,original) in span.iter_mut().zip(&inputs.arrays[PORT_C]){target.write(*original);}
            }
            let mut sampled=[0u64;BATCH_N];
            let start=Instant::now();
            for (i,sample) in sampled.iter_mut().enumerate(){
                let span=&mut bank[i*n..(i+1)*n];
                let dest=span.as_mut_ptr().cast::<f64>();
                let at=i*37%n;
                match mode{
                    "system"=>{
                        let packet=current_packet(&inputs);
                        let mut out=[u64::MAX;OUTPUT_WORDS];
                        let mut storage=OwnerStorage::default();
                        let mut heap=Heap::with_owner_storage(&mut storage);
                        let status=unsafe{mech_compact_closed_v2((&mut heap as *mut Heap).cast(),black_box(packet.as_ptr()),black_box(out.as_mut_ptr()))};
                        assert_eq!(status.status,0);
                        *sample=unsafe{*(out[0] as *const u64).add(at)};
                        assert_eq!(unsafe{mech_compact_release_owner(&mut heap,out[5] as *mut Owner)},0);
                        heap.discard_private();
                    },
                    #[cfg(direct_output)] "bounded"=>{
                        let mut owners=[compact_runtime::WorkspaceSlot::default()];
                        let mut w=compact_runtime::Workspace::new(bound,span,&mut owners).unwrap();
                        let mut heap=Heap::with_workspace(&mut w).unwrap();let mut out=[u64::MAX;OUTPUT_WORDS];
                        let status=unsafe{mech_compact_closed_v2((&mut heap as *mut Heap).cast(),black_box(inputs.input.as_ptr()),black_box(out.as_mut_ptr()))};
                        assert_eq!((status.status,out[0]),(0,dest as u64));
                        *sample=unsafe{*(out[0] as *const u64).add(at)};
                        assert_eq!(unsafe{mech_compact_release_owner(&mut heap,out[5] as *mut Owner)},0);
                        heap.discard_private();
                    },
                    #[cfg(direct_output)] "direct"=>{
                        let status=unsafe{mech_compact_f64_into_v1(black_box(inputs.input.as_ptr()),black_box(dest),n as u64)};
                        assert_eq!(status.status,0);*sample=unsafe{*dest.cast::<u64>().add(at)};
                    }
                    "c"=>{
                        unsafe{gemm_diag_strict(inputs.arrays[PORT_A].as_ptr().cast(),inputs.arrays[PORT_B].as_ptr().cast(),black_box(dest), ALPHA, BETA)};
                        *sample=unsafe{*dest.cast::<u64>().add(at)};
                    }
                    _=>unreachable!()
                }
            }
            let dt=start.elapsed().as_nanos();
            for (i,&word) in sampled.iter().enumerate(){let x=f64::from_bits(word);let y=f64::from_bits(EXPECTED[i*37%n]);assert!((x-y).abs()<=1e-9f64.max(1e-10*y.abs()));}
            if mode!="system"{for span in bank.chunks_exact(n){for (word,oracle) in span.iter().zip(EXPECTED){let x=f64::from_bits(unsafe{word.assume_init()});let y=f64::from_bits(*oracle);assert!((x-y).abs()<=1e-9f64.max(1e-10*y.abs()));}}}
            if measured{println!("batch {} {} {}",mode,BATCH_N,dt);}
        }
    }
}
