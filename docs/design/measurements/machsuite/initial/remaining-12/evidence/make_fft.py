"""Express the fixed-size radix-eight butterfly network as ordered scalar arithmetic."""
from pathlib import Path

def butterfly_eight():
    lines=["fft-eight(real<[f64]:1,8>, imag<[f64]:1,8>) => (result<([f64]:1,8, [f64]:1,8)>) :="]
    xyz = {axis:[f"{axis}{i}" for i in range(8)] for axis in "xy"}
    for axis,name in [("x","real"),("y","imag")]:
        for i,label in enumerate(xyz[axis],1):
            lines.append(f"  {label} := {name}[{i}u64]")
    index=0
    def pair(a,b):
        nonlocal index
        index+=1
        for axis in "xy":
            first,second=xyz[axis][a],xyz[axis][b]
            plus,minus=f"{axis}{a}p{index}",f"{axis}{b}m{index}"
            lines.extend([f"  {plus} := {first} + {second}",f"  {minus} := {first} - {second}"])
            xyz[axis][a],xyz[axis][b]=plus,minus

    def rotate(j,real,imag,scale="",fft4=False):
        nonlocal index
        index+=1
        x,y=xyz["x"][j],xyz["y"][j]
        xx,yy=f"x{j}r{index}",f"y{j}r{index}"
        fx=f"{x} * {real} - {y} * {imag}"
        sign="-" if fft4 else "+"
        fy=f"{x} * {imag} {sign} {y} * {real}"
        if scale:
            fx,fy=f"({fx}) * {scale}",f"({fy}) * {scale}"
        lines.extend([f"  {xx} := {fx}",f"  {yy} := {fy}"])
        xyz["x"][j],xyz["y"][j]=xx,yy

    for n in range(4):
        pair(n,n+4)
    scale="0.707106781186547524400844362104849039"
    rotate(5,"1.0","(0.0 - 1.0)",scale)
    rotate(6,"0.0","(0.0 - 1.0)")
    rotate(7,"(0.0 - 1.0)","(0.0 - 1.0)",scale)
    for n in (0,4):
        pair(n,n+2)
        pair(n+1,n+3)
        rotate(n+3,"0.0","(0.0 - 1.0)",fft4=True)
        pair(n,n+1)
        pair(n+2,n+3)
    r,im=(" ".join(xyz[axis]) for axis in "xy")
    lines.append(f"  result := ([{r}], [{im}]).")
    return "\n".join(lines)

template=Path("fft-source.mec").read_text()
Path("cases/fft-transpose/main.mec").write_text(template.replace("@FFT8@",butterfly_eight()))
