"""Icône du loader à partir de icon/source.png (silhouette noire sur fond blanc).
Sorties : app.ico (exe), app.res (ressource Windows liée par build.rs), window.rgba (128×128, icône de fenêtre),
mask.b64 (masque 128×128 zlib+base64, collé dans patch/prepare.py pour le menu F2)."""
import base64,subprocess,sys,zlib
from pathlib import Path
from PIL import Image,ImageChops,ImageDraw,ImageFilter
here=Path(__file__).resolve().parent
src=Image.open(here/'source.png').convert('L')
alpha=src.point(lambda v:0 if v>235 else min(255,int((255-v)*255/220)))
box=alpha.getbbox();alpha=alpha.crop(box)
def square(a,size,margin):
    w,h=a.size;k=(size*(1-2*margin))/max(w,h)
    a=a.resize((max(1,round(w*k)),max(1,round(h*k))),Image.LANCZOS)
    out=Image.new('L',(size,size),0);out.paste(a,((size-a.width)//2,(size-a.height)//2));return out
GOLD=(0xE8,0xB9,0x4A);TOP=(0x1A,0x34,0x60);BOT=(0x0A,0x12,0x22)
def app(size):
    S=512
    bg=Image.new('RGBA',(S,S))
    grad=Image.linear_gradient('L').resize((S,S))
    bg=Image.composite(Image.new('RGBA',(S,S),BOT+(255,)),Image.new('RGBA',(S,S),TOP+(255,)),grad)
    shape=Image.new('L',(S,S),0);d=ImageDraw.Draw(shape);d.rounded_rectangle((8,8,S-9,S-9),radius=110,fill=255)
    out=Image.new('RGBA',(S,S),(0,0,0,0));out.paste(bg,(0,0),shape)
    ring=Image.new('L',(S,S),0);ImageDraw.Draw(ring).rounded_rectangle((8,8,S-9,S-9),radius=110,outline=255,width=14)
    out.paste(Image.new('RGBA',(S,S),GOLD+(255,)),(0,0),ring)
    m=square(alpha,S,0.17)
    glow=m.filter(ImageFilter.GaussianBlur(18)).point(lambda v:v*0.45)
    out.paste(Image.new('RGBA',(S,S),GOLD+(255,)),(0,0),ImageChops.multiply(glow,shape))
    out.paste(Image.new('RGBA',(S,S),(0xF4,0xCE,0x78,255)),(0,0),m)
    return out.resize((size,size),Image.LANCZOS)
big=app(256)
big.save(here/'app.ico',sizes=[(16,16),(24,24),(32,32),(48,48),(64,64),(128,128),(256,256)])
big.save(here/'app-256.png')
(here/'window.rgba').write_bytes(app(128).tobytes())
mask=square(alpha,128,0.04)
(here/'mask.b64').write_text(base64.b64encode(zlib.compress(mask.tobytes(),9)).decode())
mask.save(here/'mask.png')
(here/'app.rc').write_text('1 ICON "app.ico"\n')
rc=Path('C:/msys64/ucrt64/bin/llvm-rc.exe')
subprocess.run([str(rc),'/FO',str(here/'app.res'),str(here/'app.rc')],check=True,cwd=here)
print('ok',len((here/'mask.b64').read_text()))
gold=Image.new('RGBA',mask.size,(0xF4,0xCE,0x78,255));gold.putalpha(mask)
(here/'hero.rgba').write_bytes(gold.tobytes())   # 128×128, icône dorée du panneau du launcher
