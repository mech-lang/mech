"""Untimed arm64 diagnostic. Replay and count reached compiled FMUL instructions.

This links the original qualification Object and identical host, with a dormant
counter stub per numerically attributed FMUL site. A private diagnostic copy
redirects only each of those four-byte FMUL words to its stub. The stub preserves
IP0/IP1, NZCV and all SIMD registers, executes the displaced instruction itself,
and resumes at the following original PC. The reserved 128-byte red zone under
the old stack pointer stays untouched. Calls return the same full output bits.
"""
from pathlib import Path
import hashlib,json,os,re,shutil,struct,subprocess,sys
D=Path(__file__).resolve().parent; arm=sys.argv[1];Q=D/'qualifications'/arm; receipt=json.loads((Q/'receipt.json').read_text());evidence={}
def sha(data):return hashlib.sha256(data).hexdigest()
def run(args,cwd):
 result=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
 if result.returncode:print(result.stderr.decode(),file=sys.stderr);result.check_returncode()
 return result
def symbols(path):return {name:int(addr,16) for addr,name in re.findall(r'(?m)^([0-9a-f]+) [a-zA-Z] (\S+)$',subprocess.check_output(['nm','-n',path],text=True))}
def segment(data,addr):
 magic,_,_,_,commands=struct.unpack_from('<5I',data);assert magic==0xfeedfacf;offset=32
 for _ in range(commands):
  cmd,width=struct.unpack_from('<II',data,offset)
  if cmd==0x19:
   vm,size,fo,fs=struct.unpack_from('<4Q',data,offset+24)
   if vm<=addr<vm+fs:return fo+addr-vm
  offset+=width
 raise ValueError(addr)
for case in ['cholesky']:
 source=receipt['forms'][case]['original'];form=Path(source['file']).parent;assert sha((form/'worker').read_bytes())==source['worker'];folder=Q/case/'term-count';folder.mkdir(exist_ok=True);meta=json.loads((Q/case/'worker-disassembly.json').read_text());sites=[(int(k),lanes) for k,lanes in source['product_fmul_lanes'].items()];stubs=[]
 # The first materializing pivot is allowed to execute on the ordinary compact
 # entry before its exclusive bank is available to the fast helper. Count both.
 meta={i['offset']:i for i in meta};root_delta=-source['helper_from_global'];core=subprocess.check_output(['xcrun','llvm-objdump','-d',str(form/'worker')],text=True).split('<_mech_compact_closed_v2>:',1)[1].split('\n\n',1)[0];root_rows=re.findall(r'(?m)^\s*([0-9a-f]+):\s+([0-9a-f]{8})\s+(\S+)([^\n]*)',core);core_start=int(root_rows[0][0],16)
 for addr,bits,op,operand in root_rows:
  offset=root_delta+int(addr,16)-core_start
  if op in ['fmul','fmul.2d']:
   meta[offset]=dict(offset=offset,op=op,bits=bits);sites.append((offset,2 if op=='fmul.2d' else 1))
 n=len(sites);extent=root_delta+len(root_rows)*4

 for i,(offset,lanes) in enumerate(sites):
  op=meta[offset];assert op['offset']==offset and op['op'] in ('fmul','fmul.2d');stubs.extend([f'.globl _gram_count_{i}',f'.no_dead_strip _gram_count_{i}',f'_gram_count_{i}:','sub sp, sp, #160','stp x16, x17, [sp]','adrp x16, _gram_hits@PAGE','add x16, x16, _gram_hits@PAGEOFF',f'ldr x17, [x16, #{i*8}]','add x17, x17, #1',f'str x17, [x16, #{i*8}]','ldp x16, x17, [sp]','add sp, sp, #160',f'.long 0x{op["bits"]}','nop'])
 (folder/'stubs.S').write_text('.text\n.p2align 2\n'+'\n'.join(stubs)+'\n');run(['clang','-c','stubs.S','-o','stubs.o'],folder)
 (folder/'report.c').write_text('#include <inttypes.h>\n#include <stdio.h>\nuint64_t gram_hits['+str(n)+'];\n__attribute__((destructor)) static void report(void) { for(int i=0; i<'+str(n)+'; ++i) fprintf(stderr,"gram-hit %d %" PRIu64 "\\n",i,gram_hits[i]); }\n');run(['clang','-c','report.c','-o','report.o'],folder)
 # Preserve the original Object's exact instruction layout and identically built host.
 run(['rustc','--edition=2024','-C','opt-level=3','-C','panic=abort','-C','link-arg='+str(form/'entry.o'),'-C','link-arg='+str(folder/'stubs.o'),'-C','link-arg='+str(folder/'report.o'),str(form/'main.rs'),'-o','linked'],folder)
 path=folder/'linked';addresses=symbols(path);entry=addresses['_'+source['symbol']];assert entry-addresses['_mech_compact_closed_v2']==source['helper_from_global'];raw=path.read_bytes();body=bytearray(raw);changes=[]
 for i,(offset,lanes) in enumerate(sites):
  at=entry+offset;dest=addresses[f'_gram_count_{i}'];fo=segment(body,at);old=int(meta[offset]['bits'],16);assert struct.unpack_from('<I',body,fo)[0]==old;delta=dest-at;assert delta%4==0 and -(1<<27)<=delta<(1<<27);branch=0x14000000|((delta//4)&0x3ffffff);struct.pack_into('<I',body,fo,branch);ret=dest+40;ret_fo=segment(body,ret);assert struct.unpack_from('<I',body,ret_fo)[0]==0xd503201f;back=at+4-ret;assert back%4==0 and -(1<<27)<=back<(1<<27);struct.pack_into('<I',body,ret_fo,0x14000000|((back//4)&0x3ffffff));changes.append(dict(symbol='compact ordinary' if offset>=root_delta else source['symbol'],site=offset,lanes=lanes,old=hex(old),branch=hex(branch),stub=dest-entry))
 patched=folder/'counted';patched.write_bytes(body);patched.chmod(0o755);run(['codesign','--force','--sign','-',str(patched)],folder)
 data=patched.read_bytes();restored=bytearray(data[segment(data,entry):segment(data,entry)+extent]);
 for ch in changes:struct.pack_into('<I',restored,ch['site'],int(ch['old'],16))
 assert bytes(restored)==raw[segment(raw,entry):segment(raw,entry)+extent]
 unpatched=run([path],folder);counted=run([patched],folder);assert counted.stdout==unpatched.stdout==(form/'call.stdout').read_bytes();hits={int(i):int(h) for i,h in re.findall(rb'gram-hit (\d+) (\d+)',counted.stderr)};assert len(hits)==len(sites);assert sum(int(h) for _,h in re.findall(rb'gram-hit (\d+) (\d+)',unpatched.stderr))==0
 for i,ch in enumerate(changes):ch['hits_across_two_calls']=hits[i]
 total=sum(ch['lanes']*hits[i] for i,ch in enumerate(changes));expected=10660;assert total==2*expected,(case,total,expected)
 pair=sum(hits[i] for i,ch in enumerate(changes) if ch['lanes']==2); scalar=sum(hits[i] for i,ch in enumerate(changes) if ch['lanes']==1);assert (pair//2,scalar//2)==((0,10660) if arm=='before' else (5130,400)),(pair,scalar);evidence[case]=dict(paired_fmul_per_call=pair//2,scalar_fmul_per_call=scalar//2,unchanged_object=source['object'],unmodified_worker=source['worker'],instrumented_worker=sha(data),full_call_stdout_equal=True,warm_actual_calls=2,fmul_terms_total=total,fmul_terms_per_call=total//2,entry_bytes_unchanged_outside_four_byte_probes=True,sites=changes)
(Q/'terms.json').write_text(json.dumps(evidence,indent=2)+'\n');print([(case,row['fmul_terms_per_call']) for case,row in evidence.items()])
