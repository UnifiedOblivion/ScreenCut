"""Conform only real product pixels. Usage: py plates.py SCRATCHPAD [plate ...]."""
import subprocess as sp
from pathlib import Path
import sys

root = Path(__file__).resolve().parents[1]
stage = Path(sys.argv[1])
out = root / 'assets'
out.mkdir(exist_ok=True)
old = stage / 'walk/raw.mp4'
takes = root / 'footage/takes'
grade = 'colorchannelmixer=rr=1.25:gg=1.305:bb=1.36'
# An additional neutral-patch trim corrects the second evening’s stronger night filter.
# Northline background #e7e5dd measured #e7dac9 after the first mixer in the new footage.
trim = ',colorchannelmixer=rr=1:gg=1.0505:bb=1.0995'
# Name, take, source in, crop (w,h,x,y), running seconds, source speed.
shots = [
 ('frame','handoff',1.32,(1152,840,670,290),2.9,.82),
 ('drop','handoff',4.65,(902,678,1658,762),2.7,1.23),
 ('window','window-edge',2.85,(1110,786,450,166),2,1.0),
 ('edge','window-edge',7.5,(694,480,980,552),2.4,.86),
 ('arrow',old,13.05,(1080,550,565,360),2.45,1.82),
 ('steps',old,18.2,(1100,550,470,447),2.55,1.56),
 ('note','edit-wave',7.7,(670,470,720,470),1.7,1.12),
 ('pixelate','edit-wave',10.35,(706,448,676,325),1.05,1.18),
 ('crop','edit-wave',12.65,(910,720,625,300),1.25,1.75),
 ('mat',old,33.65,(1296,940,437,249),1.0,.96),
 ('redact',old,23.70,(880,320,478,746),2.25,1.12),
 ('spot',old,29.1,(980,630,465,534),1.75,.98),
 ('text',old,44.75,(1298,430,44,305),1.55,1.00),
 ('colour',old,49.03,(552,410,1570,225),2.05,.72),
 ('pin',old,56.15,(1550,922,535,114),2.10,1.16),
 ('timer',old,61.55,(560,160,1000,1260),1.70,1),
 ('record',old,71.37,(998,946,1262,108),2.25,.88),
 ('recordbar',old,73.1,(424,170,1546,887),2.25,.88),
 ('history',old,84.75,(972,688,799,381),2.40,1.4),
 ('keys',old,114.22,(680,432,1054,419),3.30,.83),
]

for name, source, start, rect, duration, speed in shots:
    if sys.argv[2:] and name not in sys.argv[2:]: continue
    new = isinstance(source, str)
    filename = takes / (source + '.mp4') if new else source
    filters = [f'crop={":".join(map(str,rect))}', grade + (trim if new else ''),
               f'setpts=(PTS-STARTPTS)/{speed}', 'fps=30', 'scale=960:-2:flags=lanczos',
               'setsar=1', 'tpad=stop_mode=clone:stop_duration=0.12']
    sp.run(['ffmpeg','-loglevel','error','-y','-ss',str(start),'-i',str(filename),
            '-vf',','.join(filters),'-t',str(duration),'-an','-c:v','libx264',
            '-preset','fast','-crf','16','-pix_fmt','yuv420p','-movflags','+faststart',
            str(out/(name+'.mp4'))],check=True)
# Static insets show verbatim results, the recording switch and the clash warning at phone scale.
insets = [
 ('copied','06-toast-text',(330,58,235,149)), ('swatch','08-toast-colour',(205,55,298,148)),
 ('formats','23-settings-recording',(650,66,242,139)),
 ('conflict','28-settings-clash',(233,78,677,408)),
]
for name,source,rect in insets:
    if sys.argv[2:] and name not in sys.argv[2:]: continue
    sp.run(['ffmpeg','-loglevel','error','-y','-i',str(stage/'shots'/(source+'.png')),
            '-vf',f'crop={":".join(map(str,rect))},'+grade,'-frames:v','1',str(out/(name+'.png'))],check=True)
