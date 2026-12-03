// Rebuild the two editable HyperFrames timelines (main and Reels) from one set of scene cues.
// Round 2: product footage after the hook, the price ladder and the feature grid in the middle (as in
// Vellum v5.3), payoff insets in the bottom third, and the open-source end card.
// Round 3: a hook that freezes live motion on its first word, a proof card that says and counts the
// numbers (as Vellum's 72 MB beat does), toasts cut on their own shape, MP4 and GIF results, and the
// GitHub address as the largest line of the end card. Every on-screen fact is sourced in SPEC.md and
// COMPARISON.md.
// Round 4: headlines say the spoken phrase, a plate that changes inside its scene cuts in on its settled
// framing, the Reels shows the blur landing and gains a recording beat, and 14.6 ms scales in.
// Round 5: a faster hook with a white flash on the freeze, the window and timer beats hold on the corner
// thumbnail, insets of the annotated lines under the ticket, a longer grid hold with a legend, and the Reels'
// 15.1 MB scales in instead of counting.
// Round 6 (the owner: "smooth some of the cuts or transitions ... some of the pacing is not ideal"): every
// scene stays on screen TAIL seconds into the next one. Its footage drifts up and fades while the next
// scene's footage rises into place over it; consecutive headlines and sublines roll over inside their own
// line (the old one up and out, the new one up and in); cards fade up over the next scene's entrance. The
// hook hands over to the drop as one camera pan, so that boundary has no plate change at all. Scene times
// are rebalanced (SPEC.md, Round 6), and the proof card's second row is the faster build's recording CPU.
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'..');
const src=path.join(root,'assets');
const escape=s=>s.replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('"','&quot;');
const round=n=>Number(n.toFixed(4));
const face=path.resolve(root,'../../src/assets/fonts/Geist-latin-wght.woff2');
const icon=fs.readFileSync(path.resolve(root,'../../assets/icon.svg'),'utf8');
// The original pearl/slat paths and gradients at native proportions, without the launcher tile.
// Each use gets its own gradient ids so two marks in one document never share a definition.
const markSvg=prefix=>('<svg viewBox="91 91 330 330" xmlns="http://www.w3.org/2000/svg">'+icon.match(/<defs>[\s\S]*?<\/defs>/)[0]+icon.slice(icon.indexOf('<g transform'),icon.lastIndexOf('</svg>'))+'</svg>')
 .replace(/id="([^"]+)"/g,(m,id)=>'id="'+prefix+'-'+id+'"').replace(/url\(#([^)]+)\)/g,(m,id)=>'url(#'+prefix+'-'+id+')');
function ridge(layer){
 let dots='';
 for(let col=0;col<120;col++){
  const x=col*12, wave=40*Math.sin(x/196+layer*1.7)+14*Math.sin(x/78+.7*layer);
  for(let row=0;row<33;row++){
   const y=Math.round((70+wave)/12)*12+row*12;
   const radius=(1.85-row*.045)*(layer?1:.86), alpha=(layer?.55:.29)*Math.exp(-row/9);
   dots+='<circle cx="'+x+'" cy="'+y+'" r="'+radius.toFixed(2)+'" opacity="'+alpha.toFixed(3)+'"/>';
  }
 }
 return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1440 510"><g fill="'+(layer?'#b9d8c6':'#aabeb4')+'">'+dots+'</g></svg>';
}
// PNG size from its IHDR chunk, so each inset keeps the type scale it is given below.
const pngSize=file=>{const b=fs.readFileSync(path.join(src,file+'.png'));return [b.readUInt32BE(16),b.readUInt32BE(20)];};

// Scene type: heading and one line under it.
const art={
 frame:['Freeze the screen.','Draw around exactly what you need.'],
 drop:['Drop it here.','Drag the corner thumbnail into another app.'],
 window:['Click a window.','Hover, then click.'],
 // Round 4: each headline below is the phrase the voice says over it.
 edge:['Snap to its edge.','Snap, then check the loupe.'],
 mark:['Show the problem.','Arrows, highlights and numbered steps.'],
 edit:['Make it yours.','A note, pixelation, a crop and a background.'],
 private:['Cover the details.','Find and redact private details.'],
 spot:['Spotlight a step.','Spotlight the part that matters.'],
 text:['Copy the words.','Select text with OCR.'],
 colour:['Pick a colour.','Copy any pixel’s hex value.'],
 pin:['Pin a reference.','Pin a capture above other windows.'],
 timer:['Set a countdown.','Start the self-timer, then open the menu.'],
 record:['Record the motion.','Record a region of the screen to MP4 or GIF.'],
 // The Reels beat is 2 s, so its subline is short enough to read in it; the chip names the GIF.
 recordr:['Record the motion.','Record a region of the screen.'],
 history:['Find it in History.','Find the screenshot or recording again.'],
 keys:['Your shortcuts.','Rebind any shortcut. See both sides of a clash.']
};
// [start, scene]. Each scene runs to the next start; the last runs to the cut's length.
// The main cut is 62.5 s so the score's own cadence (from 47.5 s) closes it after two 5.5 s loops.
// Round 4: the OCR beat starts 0.25 s earlier so its selection can hold before the toast.
// Round 5: the hook ends at 2.1 s (drop lands 2.73 s); the window beat gains 0.4 s for the corner thumbnail,
// so edge onwards keeps its times up to the grid. The grid holds 1.25 s longer (whole for 2.54 s), taken from
// the end card (now 5.35 s); the proof card keeps its 5 s, since a shorter card left its lines under the
// reading floor.
// Round 6: the background beat ends 0.23 s sooner (it still holds 1.6 s), the proof card is 4.8 s (its rows
// land as the voice ends, so the silence after it is reading time, 0.3 s shorter), the price card 5.0 s and the
// grid 4.4 s (its rows reveal 0.24 s faster, so the whole grid still holds 2.5 s). That gives the five-feature
// run 0.6 s more: Spotlight, Copy and Colour 2.0, 2.0 and 1.8 s, Pin 2.2 s, the countdown 2.5 s, each with its
// own sentence. Most cuts from the grid on fall on the score's beat (x.47 and x.97 s).
const main=[[0,'frame'],[2.1,'drop'],[3.6,'name'],[5.3,'window'],[7.15,'edge'],[9,'mark'],[13.9,'edit'],[19.97,'private'],
 [23.77,'proof'],[28.57,'price'],[33.57,'grid'],[37.97,'spot'],[39.97,'text'],[41.97,'colour'],[43.77,'pin'],[45.97,'timer'],
 [48.47,'record'],[52.57,'history'],[54.47,'keys'],[57.15,'close']];
// Round 4: a 2 s recording beat before the end card, which now comes in at 15.7 s.
// Round 5: the faster hook gives its 0.4 s to the memory and redaction beat; the price beat keeps 9.3 s.
// Round 6: the memory beat and the price card each give 0.15 s to the recording beat (now 2.15 s).
const reels=[[0,'frame'],[2.1,'drop'],[3.6,'name'],[5.3,'proofr'],[9.15,'price'],[13.55,'recordr'],[15.7,'close']];
const lengths={main:62.5,reels:21.8};
// Round 6: how long a scene and its last plates stay on screen into the next scene while they hand over.
const TAIL=.34;
const footage=key=>!!art[key];
// Footage under a scene: [offset, file, width, height, top, own duration]. Plates are cut at display size by plates2.py.
const plates={
 frame:[[0,'hook',1000,800,640]],drop:[[0,'drop',1000,800,640]],window:[[0,'window',1000,800,640]],edge:[[0,'edge',1000,800,640]],
 // Round 5: under the ticket, a second camera on the annotated sentence and the Steps line at 1.42x the source.
 mark:[[0,'mark',1000,650,640],[0,'markin',1000,228,1322,4.9]],
 edit:[[0,'note',1000,844,630],[1.25,'pixelate',1000,844,630],[2.9,'crop',1000,844,630],[4.2,'mat',1000,844,630]],
 private:[[0,'redact',1000,600,640]],proofr:[[0,'redactr',1000,500,640]],spot:[[0,'spot',1000,672,640],[0,'spotin',1000,228,1340,2.0]],
 text:[[0,'text',1000,180,640]],
 colour:[[0,'colour',1000,742,630]],pin:[[0,'pin',1000,700,640]],timer:[[0,'timer',1000,868,620]],
 // The MP4 result lands on "video" and the GIF on "GIF" (round-1 'record' take, placed 0.13 s in).
 record:[[0,'record',1000,576,640],[0,'recbar',700,150,1290,1.75],[1.75,'result',1000,512,640],[2.85,'gif',1000,512,640]],
 // Reels: the recording bar, then ScreenCut's own GIF with "Saved as GIF" (round 6: at 1.0 s, on "motion").
 recordr:[[0,'record',1000,576,640],[0,'recbar',700,150,1290,1.0],[1.0,'gif',1000,512,640]],
 history:[[0,'history',1000,708,640]],keys:[[0,'keys',1000,636,640]]
};
// Payoff insets pushed in under the footage: [offset, file, scale, top, cut on its own shape].
// Round 4: the text selection holds whole, then closes and copies at 0.9 s into the text plate, so its
// toast follows it. In the Reels the blur lands 0.63 s in and the toast follows it.
// Round 6: the redaction toast follows the private beat's earlier start (1.63 s in, unchanged on screen time).
const insets={private:[1.7,'redacted',2.45,1300,true],proofr:[0.7,'redacted',2.45,1244,true],text:[0.92,'copied',3.0,900,true],
 colour:[0.85,'swatch',3.3,1430,true],keys:[1.0,'conflict',600/233,1340,false]};

const PRICE={label:'What it costs per year',rows:[['Snagit','$39'],['PicPick Pro','$36']],
 note:'Yearly list prices before discounts, 2 Dec 2026: techsmith.com, picpick.app'};
const GRID={label:'Free screenshot tools on Windows',cols:['ShareX','Greenshot','Flameshot','Snipping<br>Tool'],rows:[
 ['Drag the thumbnail into any app',[1,0,0,0]],
 ['Find private details for you',[0,0,0,1]],
 ['Pin a capture on top',[1,0,1,0]],
 ['Record the screen',[1,0,0,1]],
 ['Add a background for posting',[1,0,0,0]]],
 note:'From each app’s README or docs, 2 Dec 2026. Dash: not listed.'};
const tick=(w,s)=>'<svg viewBox="0 0 24 24" width="'+w+'" height="'+w+'" fill="none" stroke="currentColor" stroke-width="'+s+'" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12.5l4.5 4.5L19 7.5"/></svg>';

const css=`
@font-face{font-family:Geist;src:url('assets/geist.woff2') format('woff2');font-weight:100 900}*{box-sizing:border-box;margin:0}
html,body,#film{position:relative;width:1080px;height:1920px;overflow:hidden;background:#060607;color:#f4f4f4;font-family:Geist,Arial,sans-serif;font-synthesis:none;-webkit-font-smoothing:antialiased}
.ground{position:absolute;inset:0;background:radial-gradient(ellipse 76% 48% at 55% -12%,#282c2a 0,rgba(26,29,28,.66) 38%,transparent 100%),#080a09}
.ridge{position:absolute;width:1440px;height:510px;left:-145px;pointer-events:none}.far{top:1530px}.near{top:1590px}
.scene{position:absolute;inset:0;pointer-events:none;z-index:2}.head,.foot,.titlebrand,.identity,.line{position:absolute;left:80px;right:80px}
.head{top:300px;font-size:100px;font-weight:610;line-height:1.01;letter-spacing:-.068em;text-wrap:balance}.foot{top:1402px;color:#c5c8c6;font-size:39px;line-height:1.16;font-weight:440;letter-spacing:-.032em;max-width:900px}
.line{top:567px;height:2px;background:linear-gradient(90deg,#66d99c 0 7%,#3c423e 7% 100%);transform-origin:left}
/* Round 6: the headline and subline are each a one-line window; their text rolls up through it at a scene change. */
.head,.foot{clip-path:inset(-10px -60px -24px -60px)}.head>span,.foot>span{display:inline-block;will-change:transform}
.well{position:absolute;z-index:1;overflow:hidden;border-radius:12px;background:#141715;box-shadow:0 9px 36px #0008;outline:1px solid #ffffff28}
.insert{position:absolute;z-index:3;overflow:hidden;border-radius:10px;box-shadow:0 14px 34px #000a;outline:1px solid #ffffff30}.insert img{display:block;width:100%}
.insert.pill{overflow:visible;border-radius:0;box-shadow:none;outline:none;filter:drop-shadow(0 14px 26px rgb(0 0 0/.62)) drop-shadow(0 0 1px rgb(255 255 255/.18))}
.mark{position:absolute}.mark svg{display:block;width:100%;height:100%}.identity .mark{width:236px;height:236px;left:0;top:0}.identity{top:396px;height:256px}
.titlebrand{top:698px;font-size:176px;line-height:1;font-weight:630;letter-spacing:-.082em}.namecopy{top:961px;font-size:62px;max-width:900px;line-height:1.12;color:#d0d4d1}
.saved{position:absolute;left:80px;font-size:40px;letter-spacing:-.03em;font-weight:560;padding:14px 26px 16px;border-radius:12px;background:#e8ece8;color:#111713}
.count{position:absolute;left:0;right:0;top:1545px;height:300px}.count i{position:absolute;left:0;right:0;text-align:center;font-style:normal;font-size:270px;font-weight:600;letter-spacing:-.06em;line-height:1;color:#f4f6f5;opacity:0}
.count small{position:absolute;left:0;right:0;top:-30px;text-align:center;font-size:30px;color:#aeb8b2;letter-spacing:.01em}
.pf-title{position:absolute;left:78px;top:290px;width:940px;font-size:84px;font-weight:650;line-height:1.06;letter-spacing:-.035em;color:#f4f6f5}.pf-title span{display:inline-block;white-space:pre}
.pf-hero{position:absolute;left:66px;top:420px;font-weight:660;font-size:330px;line-height:1;letter-spacing:-.055em;color:#f4f6f5;transform-origin:0 70%;white-space:nowrap;font-variant-numeric:tabular-nums lining-nums}
.pf-hero small{font-size:112px;font-weight:620;letter-spacing:-.04em;margin-left:16px}
.pf-num{display:inline-block;width:1.91em;text-align:right}
.pf-cap{position:absolute;left:80px;top:770px;font-size:64px;font-weight:620;line-height:1;letter-spacing:-.03em;color:#f4f6f5}
.pf-how{position:absolute;left:80px;top:854px;width:924px;font-size:36px;font-weight:500;line-height:1.25;letter-spacing:-.012em;color:#a6aca8}
.pf-rows{position:absolute;left:78px;top:960px;width:924px;font-variant-numeric:tabular-nums lining-nums}
.pf-row{display:flex;align-items:baseline;justify-content:space-between;height:104px;padding-top:28px;font-weight:560;font-size:42px;line-height:1;letter-spacing:-.025em;color:#a6aca8;border-top:2px solid rgb(255 255 255/.1)}
.pf-row b{font-weight:650;font-size:64px;letter-spacing:-.035em;color:#f4f6f5;white-space:nowrap}.pf-row b small{font-size:30px;font-weight:500;letter-spacing:-.012em;color:#a6aca8;margin-left:12px}
/* Round 6: the recording row carries two figures, so its unit sits under them, right-aligned, and the words
   between the figures are set at the label's size in the figure's colour. */
.pf-row.two{height:152px}.pf-row.two b{display:flex;flex-direction:column;align-items:flex-end}.pf-row.two b em{font-style:normal;font-size:42px;font-weight:560;letter-spacing:-.025em}
.pf-row.two b small{margin:10px 0 0}
.pf-note{position:absolute;left:80px;top:1244px;width:924px;font-size:31px;font-weight:480;line-height:1.28;letter-spacing:-.005em;color:#aeb5b0}
.pfr-hero{position:absolute;left:70px;top:276px;font-weight:660;font-size:232px;line-height:1;letter-spacing:-.055em;color:#f4f6f5;transform-origin:0 70%;white-space:nowrap;font-variant-numeric:tabular-nums lining-nums}
.pfr-hero small{font-size:84px;font-weight:620;letter-spacing:-.04em;margin-left:12px}
.pfr-cap{position:absolute;left:80px;top:530px;font-size:50px;font-weight:600;line-height:1.1;letter-spacing:-.03em;color:#f4f6f5}.pfr-cap span{color:#a6aca8;font-weight:500}
.pfr-note{position:absolute;left:80px;top:1460px;width:924px;font-size:31px;font-weight:480;line-height:1.28;letter-spacing:-.005em;color:#aeb5b0}
.pfr-feat{position:absolute;left:80px;top:1160px;width:924px;font-size:46px;font-weight:600;line-height:1.1;letter-spacing:-.028em;color:#f4f6f5}
.pr-label,.gr-label{position:absolute;left:80px;top:300px;font-size:43px;font-weight:590;letter-spacing:-.012em;color:#a6aca8}
.pr-table{position:absolute;left:78px;top:372px;width:924px;font-variant-numeric:tabular-nums lining-nums}
.pr-row{display:flex;align-items:baseline;justify-content:space-between}
.pr-paid{height:104px;padding-top:22px;font-weight:550;font-size:56px;line-height:1;letter-spacing:-.03em;color:#a6aca8;border-bottom:2px solid rgb(255 255 255/.1)}.pr-paid small{font-size:38px;font-weight:500;letter-spacing:-.02em}
.pr-us{height:190px;padding-top:30px;font-weight:650;font-size:84px;line-height:1;letter-spacing:-.035em;color:#f4f6f5}.pr-zero{display:inline-block;font-weight:660;font-size:236px;letter-spacing:-.05em;transform-origin:100% 80%}
.pr-free{position:absolute;left:80px;top:878px;width:924px;font-size:60px;font-weight:560;line-height:1.15;letter-spacing:-.028em;color:#f4f6f5}.pr-free span{display:inline-block;margin-top:14px;font-weight:500;font-size:46px;letter-spacing:-.02em;color:#b8bfba}.pr-free em{font-style:normal}
.pr-note,.gr-note{position:absolute;left:80px;width:924px;font-size:31px;font-weight:480;line-height:1.28;letter-spacing:-.005em;color:#aeb5b0}.pr-note{top:1090px}.gr-note{top:1060px}
.gr-table{position:absolute;left:78px;top:372px;width:944px}
.gr-col{position:absolute;left:796px;top:0;width:148px;height:652px;border-radius:22px;background:rgb(244 246 245/.085);box-shadow:inset 0 0 0 1.5px rgb(244 246 245/.38)}
/* Round 3: column names in the normal-width face at the 28 px floor, on 150 px centres, so the
   longest neighbours (Greenshot 131 px, Flameshot 133 px) keep 18 px apart. */
.gr-heads{position:relative;height:132px}.gr-h{position:absolute;bottom:22px;width:136px;display:flex;justify-content:center;align-items:flex-end;text-align:center;font-size:28px;font-weight:600;line-height:1.05;letter-spacing:-.035em;color:#a6aca8}
.gr-h.us{color:#f4f6f5;font-weight:650}
/* Round 5: the dash's meaning as a legend in the header row, beside the column names. */
.gr-key{position:absolute;left:0;bottom:22px;display:flex;align-items:baseline;gap:12px;font-size:28px;font-weight:560;line-height:1.05;letter-spacing:-.02em;color:#a6aca8}.gr-key span{color:#80868a;font-size:38px;font-weight:500}
.flash{position:absolute;left:40px;top:640px;width:1000px;height:800px;border-radius:12px;background:#fff;opacity:0;z-index:3}
.gr-row{position:relative;display:flex;align-items:center;height:104px;border-top:2px solid rgb(255 255 255/.1)}.gr-row p{width:200px;font-size:30px;font-weight:560;line-height:1.08;letter-spacing:-.02em;color:#f4f6f5}
.gr-row span{position:absolute;top:0;width:136px;height:104px;display:flex;align-items:center;justify-content:center;color:#a6aca8}.gr-row span.no{color:#80868a;font-size:38px;font-weight:500}.gr-row span.us{color:#f4f6f5}
.c1{left:208px}.c2{left:358px}.c3{left:508px}.c4{left:658px}.c5{left:802px}
.en-mark{position:absolute;left:390px;top:300px;width:300px;height:300px}
.en-card{position:absolute;left:0;right:0;top:660px;display:flex;flex-direction:column;align-items:center}
.en-name{font-size:176px;font-weight:640;line-height:1;letter-spacing:-.07em;color:#f4f6f5}.en-name span{display:inline-block}
.en-sub{margin-top:30px;font-size:40px;font-weight:540;line-height:1;letter-spacing:-.02em;color:#c9cecb}
.en-url{margin-top:30px;font-size:48px;font-weight:600;line-height:1.1;letter-spacing:-.02em;color:#f4f6f5}
.en-btn{margin-top:40px;display:inline-flex;align-items:center;gap:14px;height:84px;padding:0 38px;border-radius:18px;background:linear-gradient(180deg,#fff,#e6e8e6);color:#0a0c0b;font-size:36px;font-weight:620;letter-spacing:-.015em;box-shadow:inset 0 2px 0 rgb(255 255 255/.9),inset 0 -3px 0 rgb(0 0 0/.16)}
.en-btn svg{width:30px;height:30px}.en-facts{margin-top:34px;font-size:34px;font-weight:530;letter-spacing:-.008em;color:#a6aca8}
`;

function words(key,cid){
 const m=markSvg(cid);
 if(key==='name')return '<div class="identity"><div class="mark">'+m+'</div></div><div class="titlebrand">ScreenCut</div><p class="foot namecopy">Screenshots and screen recording for Windows.</p>';
 // The GitHub address is the largest line under the logo (round-2 review, Declined list).
 if(key==='close')return '<div class="mark en-mark">'+m+'</div><div class="en-card"><div class="en-name">'+[...'ScreenCut'].map(c=>'<span>'+c+'</span>').join('')+'</div><div class="en-sub">Free and open source</div>'+
  '<div class="en-url">github.com/UnifiedOblivion/ScreenCut</div>'+
  '<div class="en-btn"><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M8 2.5v8M4.5 7.5 8 11l3.5-3.5M3 13.5h10"/></svg>Download v0.1.0</div>'+
  '<div class="en-facts">Windows 11 now. More platforms coming.</div></div>';
 if(key==='price')return '<div class="pr-label">'+PRICE.label+'</div><div class="pr-table">'+PRICE.rows.map(([n,p],i)=>'<div class="pr-row pr-paid" id="pr-r'+i+'"><span>'+n+'</span><span>'+p+' <small>/ year</small></span></div>').join('')+
  '<div class="pr-row pr-us"><span class="pr-name">ScreenCut</span><span class="pr-zero">$0</span></div></div><div class="pr-free">Free and <em>open source</em>.<br><span>For home and work. MIT licence.</span></div><div class="pr-note">'+escape(PRICE.note)+'</div>';
 if(key==='grid')return '<div class="gr-label">'+GRID.label+'</div><div class="gr-table" data-layout-allow-overlap><div class="gr-col"></div><div class="gr-heads"><div class="gr-key"><span>–</span>Not listed</div>'+GRID.cols.map((c,i)=>'<div class="gr-h c'+(i+1)+'">'+c+'</div>').join('')+'<div class="gr-h us c5">ScreenCut</div></div>'+
  GRID.rows.map(([label,cells],r)=>'<div class="gr-row" id="gr'+r+'"><p>'+label+'</p>'+cells.map((v,i)=>'<span class="c'+(i+1)+(v?'':' no')+'">'+(v?tick(44,2.6):'–')+'</span>').join('')+'<span class="c5 us">'+tick(52,3)+'</span></div>').join('')+'</div><div class="gr-note">'+escape(GRID.note)+'</div>';
 // Main proof card, on the pattern of Vellum's 72 MB beat. Evidence: docs/premium.html, Measurements.
 if(key==='proof')return '<div class="pf-title">'+'Native Rust core.'.split(' ').map(w=>'<span>'+w+' </span>').join('')+'</div>'+
  '<div class="pf-hero"><b class="pf-num" style="font-weight:inherit">15.1</b><small>MB</small></div><div class="pf-cap">of memory at idle</div>'+
  '<div class="pf-how">Working set of ScreenCut and its WebView2 processes, just started.</div>'+
  // Round 4: a speed is shown, not counted up; the label says what the 14.6 ms means to the viewer.
  '<div class="pf-rows"><div class="pf-row" id="pf-r1"><span>Screenshot ready in</span><b>14.6 ms<small>avg of 12</small></b></div>'+
  // Round 6: the faster build's recording CPU (docs/premium.html, Measurements: the two rows on the faster
  // conversion, 1280 x 720 at 30 fps): 1.7% avg on a still screen, 8.5% avg with fast pointer motion.
  '<div class="pf-row two" id="pf-r2"><span>Recording 720p</span><b><span>1.7%<em> still</em> · 8.5%<em> in motion</em></span><small>of one core</small></b></div></div>'+
  '<div class="pf-note">ScreenCut 0.1.0 on Windows 11. CPU is the average over 20 seconds.</div>';
 // Reels: the number is the headline while the voice says it, over the redacted ticket.
 if(key==='proofr'){
  // Round 4: the footage names its feature, since the voice here speaks the memory figure.
  let w='<div class="pfr-hero"><b class="pf-num" style="font-weight:inherit">15.1</b><small>MB</small></div><div class="pfr-cap">at idle <span>· native Rust core</span></div>'+
   '<div class="pfr-feat">Finds and covers private details.</div><div class="pfr-note">Working set, all processes, just started.</div>';
  return w+inset(key);
 }
 const [head,foot]=art[key];
 let w='<h2 class="head" style="top:329px"><span>'+escape(head)+'</span></h2><div class="line" style="top:557px" data-layout-ignore></div><div class="foot" style="top:464px"><span>'+escape(foot)+'</span></div>';
 w+=inset(key);
 // Round 5: a single white flash over the footage as the screen freezes.
 if(key==='frame')w+='<div class="flash" data-layout-ignore></div>';
 // The label sits 30 px above its numerals on purpose (round-2 review, item 10: space above the "1").
 if(key==='timer')w+='<div class="count"><small data-layout-allow-overflow>Self-timer</small><i>3</i><i>2</i><i>1</i></div>';
 if(key==='record')w+='<div class="saved" id="sv-mp4" style="top:1190px">Saved as MP4</div><div class="saved" id="sv-gif" style="top:1190px">Saved as GIF</div>';
 if(key==='recordr')w+='<div class="saved" id="sv-gif" style="top:1190px">Saved as GIF</div>';
 return w;
}
function inset(key){
 if(!insets[key])return '';
 const [,file,scale,top,pill]=insets[key],[pw,ph]=pngSize(file),wd=Math.round(pw*scale);
 return '<div class="insert'+(pill?' pill':'')+'" style="width:'+wd+'px;left:'+Math.round((1080-wd)/2)+'px;top:'+top+'px"><img src="assets/'+file+'.png" alt="ScreenCut result"></div>';
}

// Round 6: a headline or subline rolls through its line in 0.3 s; the subline follows 0.03 s behind.
const ROLL=.3;
// Round 6: two scene changes stay straight cuts on the score's beat, where the subject changes and a hit marks
// it: the window to the annotated ticket (9.0 s, beat 8.97 s) and the countdown to the recording (48.47 s, with
// the 'weight' hit). There the headline rolls faster (0.22 s, power3.out), so it changes with the picture.
const hardCut=(cut,a,b)=>cut==='main'&&((a==='edge'&&b==='mark')||(a==='timer'&&b==='record'));
const rollIn=(cut,a,b)=>hardCut(cut,a,b)?{d:.22,e:'power3.out'}:{d:ROLL,e:'power3.inOut'};
function timeline(key,cid,len,cut,prev,next){
 const sel='#'+cid;
 const reveal=(child,at,d=.5)=>'t.fromTo("'+sel+' '+child+'",{clipPath:"inset(0% 0% 100% 0%)",y:25},{clipPath:"inset(0% 0% 0% 0%)",y:0,duration:'+d+',ease:"power3.out"},'+at+');';
 const soft=(child,at,d=.22)=>'t.fromTo("'+sel+' '+child+'",{opacity:0,y:22,clipPath:"inset(0 0 100% 0)"},{opacity:1,y:0,clipPath:"inset(0 0 0% 0)",duration:'+d+',ease:"power2.out"},'+at+');';
 // A deterministic count-up: the tween's own progress writes the figure, so any seek shows the right digits.
 const count=(child,to,at,d)=>'(()=>{const o={v:0},e=document.querySelector("'+sel+' '+child+'");t.fromTo(o,{v:0},{v:'+to+',duration:'+d+',ease:"power2.out",onUpdate:()=>{e.textContent=o.v.toFixed(1)}},'+at+');})();';
 let s='';
 if(art[key]){
  const spans=sel+' > .head > span, '+sel+' > .foot > span';
  // Round 3: the first headline is on screen from frame 0 and settles with the footage.
  if(prev===undefined)s+='t.fromTo("'+sel+' > .head, '+sel+' > .foot",{y:12},{y:0,stagger:.03,duration:.3,ease:"power3.out"},0);';
  // Round 6: later headlines roll up into their line, in step with the outgoing headline rolling out above
  // them when the previous scene had one (power3.inOut on both, so the two never overlap in the line).
  else if(footage(prev)){const r=rollIn(cut,prev,key);s+='t.fromTo("'+spans+'",{yPercent:125,opacity:0},{yPercent:0,opacity:1,duration:'+r.d+',stagger:.03,ease:"'+r.e+'"},0);';}
  else s+='t.fromTo("'+spans+'",{yPercent:125,opacity:0},{yPercent:0,opacity:1,duration:'+ROLL+',stagger:.03,ease:"power3.out"},0);';
  // The green rule stays put between two footage scenes and draws itself after a card.
  if(!(prev&&footage(prev)))s+='t.fromTo("'+sel+' .line",{scaleX:.08},{scaleX:1,duration:.55,ease:"power2.out"},0);';
  if(next){
   // Before a card the headline clears just ahead of the cut (0.2 s), so it never sits under the card's title.
   if(footage(next)){const r=rollIn(cut,key,next);s+='t.to("'+spans+'",{yPercent:-125,opacity:0,duration:'+r.d+',stagger:.03,ease:"'+r.e+'"},'+len+');';}
   else s+='t.to("'+spans+'",{yPercent:-125,opacity:0,duration:.22,ease:"power2.in"},'+round(len-.2)+').to("'+sel+' .line",{opacity:0,duration:.22,ease:"power1.in"},'+round(len-.2)+');';
   // Toasts, chips and numerals lift away across the cut (0.08 s before it to 0.1 s after), ahead of their
   // footage, so they never sit over the next scene's picture.
   if(insets[key]||['frame','timer','record','recordr'].includes(key))s+='t.to("'+sel+' > :not(.head):not(.foot):not(.line)",{opacity:0,y:-24,duration:.18,ease:"power2.out"},'+round(len-.08)+');';
  }
 }else if(next){
  // Round 6: a card (or the name, or the Reels' memory beat) fades up across its cut (from 0.14 s before it to
  // 0.1 s after), so the next scene's first frames show it leaving instead of a blank frame before them.
  s+='t.to("'+sel+' > *",{opacity:0,y:-20,duration:.24,ease:"power1.in"},'+round(len-.14)+');';
 }
 // Round 5: the tide stops on plate frame 10 (0.333 s) and the dim lands on frame 11; the flash peaks on the
 // freeze and falls away over the dim in 0.3 s.
 if(key==='frame')s+='t.set("'+sel+' .flash",{opacity:.72},.333).to("'+sel+' .flash",{opacity:0,duration:.3,ease:"power2.out"},.34);';
 if(insets[key]){const at=insets[key][0];s+='t.fromTo("'+sel+' .insert",{opacity:0,y:36,scale:.86},{opacity:1,y:0,scale:1,duration:.5,ease:"power3.out"},'+at+').to("'+sel+' .insert",{scale:1.05,duration:'+round(Math.max(.3,len-at-.5))+',ease:"none"},'+round(at+.5)+');';}
 if(key==='timer'){
  // The app's own pill counts 3, 2, 1; these follow its changes in the plate (r2-timer 2.77, 3.75, 4.75 s at 2.125x from 1.85 s).
  s+='t.fromTo("'+sel+' .count small",{opacity:0},{opacity:1,duration:.15},0);';
  [[0,.435],[.435,.895],[.895,1.365]].forEach(([a,b],i)=>{s+='t.fromTo("'+sel+' .count i:nth-of-type('+(i+1)+')",{opacity:0,scale:1.25},{opacity:1,scale:1,duration:.12,ease:"power3.out"},'+a+').to("'+sel+' .count i:nth-of-type('+(i+1)+')",{opacity:0,duration:.06},'+round(b-.05)+');';});
  s+='t.to("'+sel+' .count small",{opacity:0,duration:.15},1.32);';
 }
 // "Keep a video" lands on the MP4 result, "or a GIF" on the GIF result. Round 6: the MP4 chip lifts away as
 // the GIF result cuts in (2.85 s), and the GIF chip takes its place.
 if(key==='record')s+=soft('#sv-mp4',1.75,.25)+'t.to("'+sel+' #sv-mp4",{opacity:0,y:-12,duration:.1,ease:"power2.in"},2.8);'+soft('#sv-gif',2.87,.3);
 if(key==='recordr')s+=soft('#sv-gif',1.01,.25);
 if(key==='name'){
  s+='t.fromTo("'+sel+' .mark svg > g > g",{x:12,y:12,opacity:0},{x:0,y:0,opacity:1,duration:.5,ease:"power3.out"},.02);';
  s+=reveal('.titlebrand',.06,.4)+reveal('.namecopy',.22,.4);
 }
 if(key==='close'){
  s+='t.fromTo("'+sel+' .en-mark",{scale:1.08,opacity:0},{scale:1,opacity:1,duration:.7,ease:"expo.out",transformOrigin:"50% 50%"},0);';
  s+='t.fromTo("'+sel+' .en-mark svg > g > g",{x:14,y:14,opacity:0},{x:0,y:0,opacity:1,duration:.5,ease:"expo.out",stagger:.06},.05);';
  s+='gsap.utils.toArray("'+sel+' .en-name span").forEach((e,i)=>t.fromTo(e,{opacity:0,y:18,clipPath:"inset(0 0 100% 0)"},{opacity:1,y:0,clipPath:"inset(0 0 0% 0)",duration:.2,ease:"power2.out"},.22+i*.04));';
  // The address lands with "Free on GitHub", the platform line with "Windows 11 now".
  s+=soft('.en-sub',.5)+soft('.en-url',.62,.3)+'t.fromTo("'+sel+' .en-btn",{opacity:0,y:18},{opacity:1,y:0,duration:.5,ease:"expo.out"},1.0);';
  // Round 5: the main card is 1.25 s shorter, so its line starts 0.5 s in, as the Reels' does, and both
  // platform lines land at 1.95 s with "Windows eleven now".
  s+='t.fromTo("'+sel+' .en-facts",{opacity:0},{opacity:1,duration:.3,ease:"power1.out"},1.95);';
 }
 if(key==='price'){
  s+=soft('.pr-label',.05,.18)+soft('#pr-r0',.12)+soft('#pr-r1',.22)+'t.fromTo("'+sel+' .pr-note",{opacity:0},{opacity:1,duration:.3,ease:"none"},.4);'+soft('.pr-name',.5,.2);
  // $0 lands on "free". Round 6: the price take is placed 0.25 s into the scene in both cuts (was 0.35 s), so
  // everything that follows the voice is 0.05-0.1 s earlier.
  s+='t.fromTo("'+sel+' .pr-zero",{opacity:0,scale:.88,y:42},{opacity:1,scale:1,y:0,duration:.5,ease:"expo.out"},1.05);'+soft('.pr-free',1.2);
  s+='t.fromTo("'+sel+' .pr-free span",{color:"#b8bfba"},{color:"#f4f6f5",duration:.25,ease:"power1.out"},1.85);';
  // Main: the card holds through "Open source too" (placed 3.68 s in) and marks the words as they are said.
  if(cut==='main')s+='t.fromTo("'+sel+' .pr-free em",{color:"#f4f6f5"},{color:"#7ce7ac",duration:.3,ease:"power1.out"},3.8);';
 }
 if(key==='grid'){
  s+=soft('.gr-label',.05,.18)+'t.fromTo("'+sel+' .gr-col",{opacity:0,scaleY:.2,transformOrigin:"50% 0%"},{opacity:1,scaleY:1,duration:.5,ease:"expo.out"},.2);'+soft('.gr-heads',.08,.2);
  // One row at a time, each with its ScreenCut check; the column lights on "all five" (grid take 1.3 s in).
  // Round 6: rows every 0.3 s (was 0.36 s), so the whole grid is up by 1.91 s and holds 2.5 s.
  GRID.rows.forEach((r,i)=>{const at=round(.25+i*.3);s+=soft('#gr'+i,at,.24)+'t.fromTo("'+sel+' #gr'+i+' .us svg",{opacity:0,scale:.3},{opacity:1,scale:1,duration:.34,ease:"power3.out"},'+round(at+.12)+');';});
  s+='t.fromTo("'+sel+' .gr-note",{opacity:0},{opacity:1,duration:.3,ease:"none"},.12);';
  s+='t.to("'+sel+' .gr-col",{background:"rgba(124,231,172,.16)",boxShadow:"inset 0 0 0 2px rgba(124,231,172,.85)",duration:.3,ease:"power2.out"},2.5).to("'+sel+' .gr-row .us",{color:"#7ce7ac",duration:.3,stagger:.04,ease:"power1.out"},2.5);';
 }
 if(key==='proof'){
  // Voice: "Fifteen" 0.46 s, "point one" 0.9-1.2 s, "megabytes" 1.65-2.1 s, "at idle" 2.2-2.75 s into the scene.
  // Round 6: the caption and its scope line come with "megabytes", and the two rows land with "idle" (2.3 and
  // 2.5 s; round 5 2.9 and 3.5 s), so the second row, now two figures, is readable for 2.25 s before the card
  // fades at its 4.8 s cut (its floor is 2.18 s for 8 words), and the silence after the voice is reading time.
  s+='gsap.utils.toArray("'+sel+' .pf-title span").forEach((e,i)=>t.fromTo(e,{opacity:0,y:18,clipPath:"inset(0 0 100% 0)"},{opacity:1,y:0,clipPath:"inset(0 0 0% 0)",duration:.13,ease:"power2.out"},.03+i*.067));';
  s+='t.fromTo("'+sel+' .pf-hero",{opacity:0,scale:.91,y:28},{opacity:1,scale:1,y:0,duration:.5,ease:"expo.out"},.4);'+count('.pf-num',15.1,.4,.85);
  s+='t.fromTo("'+sel+' .pf-note",{opacity:0},{opacity:1,duration:.3,ease:"none"},1.2);'+soft('.pf-cap',1.75)+soft('.pf-how',1.9,.2);
  s+=soft('#pf-r1',2.3,.22)+'t.fromTo("'+sel+' #pf-r1 b",{scale:.72,opacity:0},{scale:1,opacity:1,duration:.42,ease:"expo.out",transformOrigin:"100% 70%"},2.35);';
  s+=soft('#pf-r2',2.5,.22)+'t.fromTo("'+sel+' #pf-r2 b",{scale:.72,opacity:0},{scale:1,opacity:1,duration:.42,ease:"expo.out",transformOrigin:"100% 40%"},2.55);';
 }
 if(key==='proofr'){
  // Voice placed 0.25 s in: "Fifteen" 0.35 s, "point one" 0.8-1.1 s, "at idle" 2.1-2.7 s. Round 5: the
  // figure scales in whole with the footage and is settled before the blur (0.63 s), so the two motions no
  // longer run together; it no longer counts up.
  s+='t.fromTo("'+sel+' .pfr-hero",{opacity:0,scale:.72,y:24},{opacity:1,scale:1,y:0,duration:.42,ease:"expo.out"},.03);';
  s+=soft('.pfr-cap',1.95,.25)+'t.fromTo("'+sel+' .pfr-note",{opacity:0},{opacity:1,duration:.3,ease:"none"},.9);';
  // The feature line lands with the blur (0.63 s in), just before the toast.
  s+=soft('.pfr-feat',.62,.25);
 }
 return 'const t=gsap.timeline({paused:true});'+s+'window.__timelines=window.__timelines||{};window.__timelines["'+cid+'"]=t;';
}

for(const [cut,scenes] of [['main',main],['reels',reels]]){
 const duration=lengths[cut];
 const dir=cut==='main'?root:path.join(root,'cutdown'), assets=path.join(dir,'assets');
 fs.mkdirSync(assets,{recursive:true});
 fs.copyFileSync(face,path.join(assets,'geist.woff2'));fs.copyFileSync(path.join(root,'node_modules/gsap/dist/gsap.min.js'),path.join(assets,'gsap.min.js'));
 for(let i=0;i<2;i++)fs.writeFileSync(path.join(assets,'ridge'+i+'.svg'),ridge(i));
 const copy=name=>{if(dir!==root)fs.copyFileSync(path.join(src,name),path.join(assets,name))};
 const comps=path.join(dir,'compositions');fs.mkdirSync(comps,{recursive:true});
 for(const f of fs.readdirSync(comps))if(f.endsWith('.html'))fs.rmSync(path.join(comps,f));
 let html='',motions='';
 // Round 6: the hook's last framing is the drop plate's first (plates2.py pans on from it), so those two plates
 // meet with no handover, and the two beat cuts (hardCut) swap plates on the frame. Every other pair of scenes
 // overlaps by TAIL.
 const joined=(a,b)=>(a==='frame'&&b==='drop')||hardCut(cut,a,b);
 for(let i=0;i<scenes.length;i++){
  const [start,key]=scenes[i],len=round((scenes[i+1]?.[0]??duration)-start);
  const prev=scenes[i-1]?.[1],after=scenes[i+1]?.[1];
  const cid='type-'+key;
  if(insets[key])copy(insets[key][1]+'.png');
  fs.writeFileSync(path.join(comps,key+'.html'),'<template><div id="'+cid+'" class="scene" data-composition-id="'+cid+'" data-width="1080" data-height="1920">'+words(key,cid)+'</div><script>{'+timeline(key,cid,len,cut,prev,after)+'}</script></template>\n');
  html+='<section id="s-'+key+'" class="scene clip" data-track-kind="graphics" data-start="'+start+'" data-duration="'+round(len+(after?TAIL:0))+'" data-track-index="2" data-composition-id="'+cid+'" data-composition-src="compositions/'+key+'.html" data-width="1080" data-height="1920"></section>\n';
  const list=plates[key]??[];
  for(const [j,[offset,file,w,h,top,own]] of list.entries()){
   const s=round(start+offset);
   const following=list.slice(j+1).find(p=>p[0]>offset&&p[5]===undefined);
   let d=round(own??Math.min(following?following[0]:len,len)-offset);if(d<=0)continue;
   const end=round(s+d);
   copy(file+'.mp4');
   // Round 6: a plate that lasts to its scene's cut stays TAIL longer on its held last picture (plates2.py cuts
   // every plate 0.4 s long) and drifts up 40 px as it fades, under the next scene's footage rising into place.
   const side=['recbar','markin','spotin'].includes(file);
   if(end>=round(start+len)&&after&&!joined(key,after)){
    d=round(d+TAIL);
    // Under the next scene's footage it fades evenly over TAIL (the new picture covers most of it); before a card,
    // and for the line insets under a plate, it clears fast.
    motions+=(footage(after)&&!side?'tl.to("#v-'+file+'",{opacity:0,y:-40,duration:'+TAIL+',ease:"sine.inOut"},'+end+');\n'
     :'tl.to("#v-'+file+'",{opacity:0,y:-40,duration:.26,ease:"power2.out"},'+round(end-.04)+');\n');
   }else if(own!==undefined&&end<round(start+len)){
    // A side plate that ends inside its scene (the recording bar) slips down and out instead of vanishing.
    motions+='tl.to("#v-'+file+'",{opacity:0,y:24,duration:.22,ease:"power2.in"},'+round(end-.22)+');\n';
   }
   // Plates that run beside the scene's main plate (the recording bar, the round-5 line insets) get their own track.
   const track=side?4:3;
   html+='<video id="v-'+file+'" class="well clip" data-start="'+s+'" data-duration="'+d+'" data-track-index="'+track+'" style="width:'+w+'px;height:'+h+'px;left:'+(1080-w)/2+'px;top:'+top+'px" src="assets/'+file+'.mp4" muted playsinline></video>\n';
   // The first scene's footage is whole on frame 0. Round 4: a plate that changes inside its scene (the edit's
   // plates, the MP4 and GIF results) cuts in on its settled framing. Round 6: a scene's footage rises 48 px
   // into place as it fades in over the outgoing footage (it was a 0.32 s clip-path reveal after a straight cut).
   // It is opaque within 0.16 s, so the double exposure lasts about four frames.
   if(offset===0&&s>0&&!joined(prev,key))motions+='tl.fromTo("#v-'+file+'",{opacity:0},{opacity:1,duration:.16,ease:"power1.out",immediateRender:false},'+s+').fromTo("#v-'+file+'",{y:48},{y:0,duration:.5,ease:"power3.out",immediateRender:false},'+s+');\n';
   // Round 6: as the recording plate's camera narrows onto the recorded region (plates2.py, 1.40-1.74 s), its
   // foot is clipped from 576 to the MP4's 512 px, so the saved MP4 cuts in on the same frame.
   if(file==='record'&&key==='record')motions+='tl.fromTo("#v-record",{clipPath:"inset(0px 0px 0px 0px round 12px)"},{clipPath:"inset(0px 0px 64px 0px round 12px)",duration:.34,ease:"sine.inOut",immediateRender:false},'+round(s+1.4)+');\n';
  }
 }
 const content='<!doctype html><html lang="en"><head><meta charset="UTF-8"><meta name="viewport" content="width=1080,height=1920"><title>ScreenCut launch · '+cut+'</title><script src="assets/gsap.min.js"></script><style>'+css+'</style></head><body><main id="film" data-composition-id="'+cut+'" data-width="1080" data-height="1920" data-start="0" data-duration="'+duration+'" data-fps="30"><div class="ground" data-layout-ignore></div><img class="ridge far" src="assets/ridge0.svg" alt="" data-layout-ignore><img class="ridge near" src="assets/ridge1.svg" alt="" data-layout-ignore>\n'+html+'<audio id="mix" class="clip" data-start="0" data-duration="'+duration+'" data-track-index="6" src="assets/mix.wav"></audio></main><script>window.__timelines=window.__timelines||{};const tl=gsap.timeline({paused:true});tl.to(".far",{x:58,y:-32,ease:"sine.inOut",duration:'+duration+'},0).to(".near",{x:-87,y:-45,ease:"sine.inOut",duration:'+duration+'},0);\n'+motions+'window.__timelines["'+cut+'"]=tl;</script></body></html>\n';
 fs.writeFileSync(path.join(dir,'index.html'),content);
}
export {main,reels,lengths};
