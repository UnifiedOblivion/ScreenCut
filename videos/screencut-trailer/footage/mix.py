"""Score a new edit from the owner's instrumental and Foley masters, then master the stereo sum."""
from pathlib import Path
import json, subprocess as sp, sys
import numpy as np
from scipy.ndimage import gaussian_filter1d
from scipy.io.wavfile import write

root=Path(__file__).resolve().parents[1]
ref=Path(sys.argv[1])/'footage/audio52'
rate=48000
def read(file):
    return np.frombuffer(sp.check_output(['ffmpeg','-v','error','-i',str(file),'-ac','2','-ar',str(rate),'-f','f32le','-']),dtype='<f4').reshape(-1,2).copy()
def rms(a):
    return np.sqrt(np.mean(a**2))
def place(track,clip,t):
    i=round(t*rate); n=min(len(clip),len(track)-i)
    if n>0: track[i:i+n]+=clip[:n]
def fade(clip,sec):
    n=min(round(sec*rate),len(clip)//2)
    clip[:n]*=np.linspace(0,1,n)[:,None];clip[-n:]*=np.linspace(1,0,n)[:,None]
    return clip
score=read(ref/'music-B.mp3')
for cut,sequence in json.loads(sys.argv[2]).items():
    long=cut=='main'
    length=62.5 if long else 21.8
    voice=np.zeros((round(rate*length),2),np.float32); music=voice.copy(); fx=voice.copy()
    env=np.zeros(round(length*100)+1)
    for i,(t,key,*part) in enumerate(sequence):
        a=read(root/'footage/takes'/(key+'.mp3'))
        # Round 5: a take split into parts (its key placed more than once) keeps the whole take's level, so
        # its sentences sound as they did before the split.
        split=sum(1 for s in sequence if s[1]==key)>1
        gain=.12/rms(a[np.max(abs(a),axis=1)>.015]) if split else None
        # Round 4: an optional length keeps only the head of a take (cut in a pause), with a 60 ms fade out.
        if part and part[0] is not None:
            a=a[:round(part[0]*rate)]
            n=round(.06*rate); a[-n:]*=np.linspace(1,0,n)[:,None]
        # Round 5: an optional start (fourth value) drops the head of a take, cut in a pause.
        if len(part)>1:
            a=a[round(part[1]*rate):]
        following=sequence[i+1][0] if i+1<len(sequence) else length
        # Only encoder padding may occupy the next cue's head.
        allowed=round((following-t)*rate)
        if len(a)>allowed:
            assert np.max(np.abs(a[allowed:]))<.02,(key,'speech overlap')
            a=a[:allowed]
        active=a[np.max(abs(a),axis=1)>.015]
        a*=gain if split else .12/rms(active)
        place(voice,fade(a,.008),t)
        env[round(t*100):round((t+len(a)/rate)*100)]=1
    # Four-beat multiples preserve the felt-piano pulse. Give each cut the final cadence.
    # Round 2: the main cut loops back 5.5 s at 31 s so the cadence (from 47.5 s) closes the 57 s cut.
    # Round 3: the same 5.5 s loop runs twice (31 s and 36.5 s), so the score reaches its cadence at
    # 58.5 s without another cut and closes the 62.5 s cut on the same 47.5-51.5 s ending.
    # Round 4: the Reels' third phrase runs one bar (2 s at 120 BPM) longer, under the new recording beat,
    # so the cadence still enters 2.3 s into the end card (now 18 s) and closes the 21.8 s cut as before.
    phrases=[(0,0),(31,25.5),(36.5,25.5)] if long else [(0,0),(5.5,7.5),(10,20),(18,47.5)]
    for i,(at,src) in enumerate(phrases):
        end=phrases[i+1][0] if i+1<len(phrases) else length
        a=score[round(src*rate):round((src+end-at)*rate)].copy()
        place(music,fade(a,.035),at)
    duck=np.interp(np.arange(len(music))/rate,np.arange(len(env))*.01,gaussian_filter1d(env.astype(float),12))
    music*=.058/rms(music)
    music*=10**((-4.0*duck[:,None])/20)
    # Foley sits on the visible actions in the plates (frame-change peaks measured per plate).
    # Round 4 hook (take r2-hook, filmed again): the freeze (0.35 s), the overlay closing on release (2.40 s),
    # the thumbnail lifting (3.28 s) and the artwork landing on the board (3.58 s), measured in the plates.
    # Round 5: the faster hook moves the release to 2.07 s, the lift to 2.48 s, the landing to 2.73 s and the
    # name card to 3.6 s (plate frames 62, 3 + 8.5 and 19).
    cues=[(.35,'key'),(2.07,'key'),(2.48,'air'),(2.73,'key'),(3.6,'mark')]
    # Round 4: the spotlight's dim (37.95 s) and the OCR release (40.13 s) from the new plates; in the Reels
    # the blur (6.33 s), the cut to recording (13.7 s), the GIF (14.55 s) and the end card (15.7 s).
    # Round 5: each cue moves with its scene (+1.25 s from the spotlight on). New plates: the window click at
    # 6.43 s (window frame 34), the OCR release at 41.38 s (text frame 28), the pin's scroll jump at 44.53 s
    # (pin frame 16), the timer's cut into the dimmed drag at 47.4 s (frame 42) and its capture landing in the
    # corner at 47.9 s (frame 57). In the Reels the blur is at 5.93 s.
    # Round 6: each cue moves with its rebalanced scene (compose.mjs): the redaction 21.60 s, $0 29.62 s, the
    # grid's column 36.07 s, the spotlight's dim 38.37 s, the OCR release 40.90 s, the colour toast 42.97 s, the
    # pin's jump 44.30 s, the timer's drag 47.37 s and its thumbnail 47.89 s, the cut to recording 48.47 s, the
    # MP4 50.22 s and the GIF 51.32 s, the clash inset 55.47 s. Reels: $0 10.20 s, the cut to recording 13.55 s.
    cues+=([(6.43,'key'),(9.05,'ink'),(10.55,'ink'),(11.7,'ink'),(14.27,'ink'),(18.0,'key'),(18.37,'air'),(21.60,'air'),(29.62,'weight'),
            (36.07,'key'),(38.37,'air'),(40.90,'key'),(42.97,'key'),(44.30,'air'),(47.37,'key'),(47.89,'key'),(48.47,'weight'),(50.22,'key'),(51.32,'key'),(55.47,'key'),(57.15,'mark')]
           if long else [(5.93,'air'),(10.20,'weight'),(13.55,'weight'),(14.55,'key'),(15.7,'mark')])
    for t,name in cues:
        a=read(ref/('clip-'+name+'.wav')); a*=.13/max(abs(a).max(),1e-6)
        attack=np.argmax(abs(a).max(axis=1))/rate
        place(fx,a,max(0,t+.033-attack))
    out=root/('assets' if long else 'cutdown/assets');out.mkdir(exist_ok=True,parents=True)
    premix=root/'footage/takes'/(cut+'-premix.wav')
    write(premix,rate,(music+fx+voice).astype('float32'))
    filt='loudnorm=I=-14:TP=-2.4:LRA=6'
    def measure(file):
        result=sp.run(['ffmpeg','-hide_banner','-i',str(file),'-af',filt+':print_format=json','-f','null','-'],capture_output=True,text=True,check=True)
        return json.loads(result.stderr[result.stderr.rfind('{'):result.stderr.rfind('}')+1])
    m=measure(premix)
    args=':'.join('measured_'+key+'='+m['input_'+key.lower()] for key in ('I','TP','LRA','thresh'))
    stage=root/'footage/takes'/(cut+'-loudnorm.wav')
    sp.run(['ffmpeg','-loglevel','error','-y','-i',str(premix),'-af',filt+':'+args+':offset='+m['target_offset']+':linear=true','-ar',str(rate),'-c:a','pcm_s24le',str(stage)],check=True)
    # Round 6: the narration's peaks rule out a linear gain, so loudnorm runs in dynamic mode and lands 0.5-0.6 LU
    # under -14 LUFS (the AAC encode then takes off about 0.1 LU more). A last linear trim moves the master up to
    # -14 LUFS, stopping where its true peak reaches -2 dBTP, since the encode raises the peak by about 0.6 dB.
    m=measure(stage)
    gain=min(-14-float(m['input_i']),-2-float(m['input_tp']))
    sp.run(['ffmpeg','-loglevel','error','-y','-i',str(stage),'-af',f'volume={gain:.2f}dB','-ar',str(rate),'-c:a','pcm_s24le',str(out/'mix.wav')],check=True)
    print(cut,'loudnorm',m['input_i'],'LUFS',m['input_tp'],'dBTP; trim',f'{gain:+.2f} dB')
