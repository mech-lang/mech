"""Bind every PC-relative q-register literal to the measured leaf."""
import subprocess,re
from profile_radix_hot_paths import OBJDUMP
from audit_shared_right_lane_products import machine_words
from audit_deinterleaved_halfword_packs import checked_leaf as instructions_only

def disassemble(path,symbol):
    return subprocess.check_output([OBJDUMP,'-d','--disassemble-zeroes','--disassemble-symbols='+symbol,path],text=True)

def literals(asm):
    origin,words=machine_words(asm)
    out={}
    for address in re.findall(r'\bldr\s+q\d+, 0x([a-f0-9]+)',asm):
        at=int(address,16)-origin
        out[str(at)]=[words[at+i*4] for i in range(4)]
    return out

def checked_leaf(binary,fact,role):
    address,words=instructions_only(binary,fact,role)
    asm=disassemble(binary,fact['symbol'])
    assert literals(asm)==fact['mask_words'][role],(binary,role)
    return address,words
