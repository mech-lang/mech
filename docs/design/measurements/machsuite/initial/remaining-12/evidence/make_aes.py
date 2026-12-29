"""The original benchmark's public AES S-box constants accompany its round maps."""
from pathlib import Path
import re
data=Path("upstream/aes/aes/aes.c").read_text()
table=re.search(r"const uint8_t sbox\[256\] = \{(.*?)\};",data,re.S).group(1)
values=[int(x,16) for x in re.findall(r"0x[0-9a-f]{2}",table)]
assert len(values)==256
template=Path("aes-source.mec").read_text()
Path("cases/aes/main.mec").write_text(template.replace("@SBOX@"," ".join(f"{x}u64" for x in values)))
