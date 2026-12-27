"""Re-render the existing articulated snail before frame 0 and export coverage
from the original shell, neck, foot and water geometry for the first 124 frames."""
from pathlib import Path
import os,sys,subprocess
import numpy as np, cv2 as cv
dest=Path(sys.argv[1]).absolute()
stop=Path(__file__).resolve().parent.parent/'threshold/last-stop/one-take'
os.chdir(stop)
(dest/'surface').mkdir(exist_ok=True)
(dest/'frames').mkdir(exist_ok=True)
src=(stop/'approach.py').read_text().split('def render():')[0]
# Keep all the subpixel coverage from the original projection. The iris
# supersedes the previous contour where the stairs reach the grass.
src=src.replace('    return base\n', '''    if n>=94:
        a=a*(1-rimLock*(1-cover))+vAlpha*(rimLock*(1-cover))
    if n>82:
        a=a*(1-bare)+bare*vAlpha
    return base,a
''')
file=dest/'project.dylib'
subprocess.run(['clang++','-std=c++17','-O3','-dynamiclib','projection.cpp','-o',str(file)],check=True)
sys.argv=[str(stop/'approach.py'),str(file)]
ns={'__file__':sys.argv[0]}
exec(compile(src,sys.argv[0],"exec"),ns)
for n in range(-167,124):
    pic,m=ns['approach'](n)
    if n<0:
        pic=ns['finish'](pic,n)
        cv.imwrite(str(dest/'frames'/('%03d.png'%n)),pic,[cv.IMWRITE_PNG_COMPRESSION,1])
    cv.imwrite(str(dest/'surface'/('%03d.png'%n)),np.uint8(m.clip(0,1)*255+.5))
