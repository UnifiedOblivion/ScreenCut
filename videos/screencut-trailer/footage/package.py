"""Decode both masters for review, build the cover and package the actual delivery files."""
import io, shutil, subprocess as sp, zipfile
from pathlib import Path
from PIL import Image, ImageDraw
root=Path(__file__).resolve().parents[1]
def frame(file,t,w):
    data=sp.check_output(['ffmpeg','-v','error','-ss',str(t),'-i',str(file),'-vf',f'scale={w}:-2:flags=lanczos','-frames:v','1','-f','image2pipe','-c:v','png','-'])
    return Image.open(io.BytesIO(data)).convert('RGB')
# Round 3: one or two instants per beat, after its entrance has settled. Round 4 adds the OCR hold
# (39.95 s), shows History pushed in (52.9 s), and the Reels' blur, recording beat and later end card.
# Round 5: the faster hook (selection whole 1.93 s, drop landed 2.73 s), the window's corner thumbnail
# (6.9 s), the line insets (12.6 s, 39.6 s), the full grid (37.6 s), the pin after its jump (44.8 s), the
# timer's corner thumbnail (48.1 s), and the Reels' figure settled before the blur (5.6 s).
# Round 6: the same beats at their rebalanced times (proof rows 27.6 s, grid 37.0 s, spotlight 39.4 s, the
# copy and colour toasts 40.9 and 42.9 s, the timer's thumbnail 48.2 s, MP4 50.6 s, GIF 51.8 s).
times={'main':[.3,.4,1.2,1.95,2.9,4.3,5.9,6.9,8.2,10.5,12.6,15.0,17.0,18.7,19.6,22.8,25.8,27.6,30.3,33.2,37.0,39.4,40.9,42.9,
               44.8,46.6,48.2,49.0,50.6,51.8,54.0,55.8,58.0,61.5],
       'reels':[.3,.4,1.2,1.95,2.9,4.3,5.6,6.2,8.5,10.6,12.8,14.2,15.2,17.5,20.8]}
for cut,instants in times.items():
    film=root/'renders'/f'screencut-{cut}.mp4'
    out=root/'snaps'/f'{cut}-phone'
    out.mkdir(exist_ok=True,parents=True)
    cells=[]
    for t in instants:
        im=frame(film,t,360); im.save(out/f'{t:05.2f}s.png'); cells.append(im)
    cols=5 if cut=='main' else 3
    w=216;h=384
    sheet=Image.new('RGB',(cols*(w+8)+8,((len(cells)+cols-1)//cols)*(h+30)+8),'#202421')
    draw=ImageDraw.Draw(sheet)
    for i,(t,im) in enumerate(zip(instants,cells)):
        x=8+(i%cols)*(w+8);y=8+(i//cols)*(h+30)
        sheet.paste(im.resize((w,h),Image.Resampling.LANCZOS),(x,y)); draw.text((x,y+h+4),f'{t:.2f} s',fill='#d4ded7')
    sheet.save(root/'snaps'/f'{cut}-contact.png')
# Round 2: the cover is built by footage/cover.mjs (one payoff, the thumbnail drag; facts inside the 4:5 crop).
cover=root/'cover/screencut.png'
assert cover.exists(),'run node footage/cover.mjs first'
copy=(root/'SOCIAL.md').read_text(encoding='utf8')
outputs=[]
for platform,cut,heading,end in [('Instagram','reels','Instagram Reels','X'),('X','main','X','Upload')]:
    out=root/'upload'/platform;out.mkdir(exist_ok=True,parents=True)
    video=out/f'screencut-{cut}.mp4';shutil.copyfile(root/'renders'/video.name,video)
    thumb=out/'screencut-cover.png';shutil.copyfile(cover,thumb)
    caption=out/'caption.txt';caption.write_text(copy.split('## '+heading+'\n')[1].split('\n## '+end+'\n')[0].strip()+'\n',encoding='utf8')
    outputs.extend([video,thumb,caption])
archive=root/'screencut-0.1.0-upload.zip'
with zipfile.ZipFile(archive,'w',compression=zipfile.ZIP_STORED) as z:
    for file in outputs:z.write(file,file.relative_to(root/'upload'))
with zipfile.ZipFile(archive) as z:
    assert len(z.namelist())==6 and z.testzip() is None
