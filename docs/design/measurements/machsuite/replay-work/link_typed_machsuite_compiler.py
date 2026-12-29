from pathlib import Path
import json, subprocess, sys
from recover_workers import digest, read, write

stem, comparator = sys.argv[1:3]
folder=Path(stem+'-compiler')
receipt=folder/'provenance.json'
data=read(receipt)
args=read(Path(comparator+'-compiler/driver-link.json'))
driver=folder.resolve()/'candidate-driver'
assert args[-3].endswith('/typed-driver.rs') and args[-2]=='-o'
gpu, = [Path(flag.split('=',1)[1]) for flag in args if flag.startswith('mech_gpu=')]
assert data['gpu_sha256']==digest(gpu)
untyped=folder/'cargo-example'
assert not untyped.exists() and data['driver_sha256']==digest(driver)
driver.rename(untyped)
cmd=[*args[:-1],str(driver)]
write(folder/'driver-link.json',cmd)
subprocess.run(cmd,check=True)
write(receipt,{**data,'driver_sha256':digest(driver),'typed_driver_source_sha256':digest(Path(args[-3]))})
print(data['commit'],digest(driver))
