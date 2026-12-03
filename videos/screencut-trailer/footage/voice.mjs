// Generate only missing takes. Each attempt is reserved in the local ledger before dispatch.
// From the trailer root: node footage/voice.mjs speak | verify main | verify reels
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {execFileSync} from 'node:child_process';
const dir=path.dirname(fileURLToPath(import.meta.url));
const ledger=path.join(dir,'calls.jsonl');
const takes=path.join(dir,'takes');
fs.mkdirSync(takes,{recursive:true});
const lines=[
 ['frame','Freeze the screen. Frame the wave.'],
 ['drop','Drag it straight onto the board.'],
 ['name','Meet ScreenCut. Screenshots and screen recording for Windows.'],
 ['memory','Fifteen point one megabytes at idle.'],
 ['speed','Fourteen point six milliseconds from release to thumbnail.'],
 ['window','Click a window. Snap to its edge. Check the last pixel.'],
 ['mark','Draw an arrow. Highlight the problem. Number the steps.'],
 ['edit','Add a note, crop the image, and give it a background.'],
 ['private','Find and cover private details before you share.'],
 ['ocr','Copy the words. Pick a colour.'],
 ['pin','Pin a reference. Give yourself a countdown.'],
 ['record','Record the motion. Keep a video or a GIF.'],
 ['history','Find it in History. Make every shortcut yours.'],
 ['close','Free on GitHub. For Windows eleven.'],
 // Round 2. The takes above stay on disk; mark, private, pin, record, history and memory are reused unchanged.
 ['frame2','Freeze the screen. Frame what you need.'],
 ['drop2','Then drag it straight into your work.'],
 ['name2','Meet ScreenCut.'],
 ['window2','Click a window. Snap to its edge.'],
 ['edit2','Add a note. Pixelate a detail. Crop it, and give it a background.'],
 ['price','ScreenCut is free, at home and at work.'],
 ['open','Open source too.'],
 ['look','Spotlight a step. Copy the words. Pick a colour.'],
 ['close2','Windows eleven now. More platforms coming.'],
 // GIF output failed twice while filming 0.1.0, so the recording line names only the video.
 ['record2','Record the motion. Save it as a video.'],
 // Round 3. GIF works again (commit 33755d7), so the round-1 'record' take returns; 'memory' is reused.
 ['dropin','Drop it into your work.'],
 ['grid','ScreenCut does all five.'],
 ['close3','Free on GitHub. Windows eleven now. More platforms coming.'],
 // Round 4: the timer's headline is the spoken phrase, and "Give yourself a countdown." is too long for one
 // headline line, so this take replaces 'pin'.
 ['pin2','Pin a reference. Set a countdown.']
];
// In-points (seconds). Each line is placed against its scene cut in compose.mjs. A third value keeps only
// that many seconds of the take. Round 4: 'pin2' puts "Set" on the timer cut (44.75 s); the Reels' new
// recording beat (13.7 s) says "Record the motion." from the 'record' take, cut in its pause before "Keep",
// and the end card's line moves 2 s later with the card.
// Round 5: no new takes. A fourth value starts the take that many seconds in, so 'frame2' is split in its
// pause: "Freeze the screen." (0.07-1.02 s) stays at 0, and "Frame what you need." (from 1.40 s in the take)
// moves 0.37 s earlier, leaving 0.17 s of silence (was 0.46 s); "Drop it into your work." follows "need."
// after 0.11 s of silence (was 0.17 s, which speech-to-text reads as 0.3 s). Every later line moves with its scene: name2 -0.5 s; look, pin2, record and history +1.25 s
// (the grid holds 1.25 s longer); close3 +1.15 s, 0.5 s into the shorter end card as in the Reels. The Reels'
// memory line moves 0.4 s earlier with its beat.
// Round 6: no new takes. Lines move with their rebalanced scenes (compose.mjs), and three takes are split in their
// pauses so each sentence starts on its own picture: 'look' at 1.40 and 2.92 s ("Spotlight a step." 0.5 s into the
// spotlight beat, "Copy the words." 0.45 s into the text beat, "Pick a colour." 0.33 s into the colour beat; they
// ran back to back with 0.5 s gaps), 'pin2' at 1.38 s ("Set" stays 0.17 s after the timer cut) and 'history' at
// 1.42 s ("Make every shortcut yours." 0.28 s into the shortcuts beat; it began on that cut). The price take sits
// 0.25 s into its card (was 0.35 s). SPEC.md's narration table lists every placement.
export const main=[[0,'frame2',1.10],[1.11,'frame2',null,1.40],[2.35,'dropin'],[3.70,'name2'],[5.8,'window2'],[9.15,'mark'],[14.05,'edit2'],[20.22,'private'],[24.12,'memory'],[28.82,'price'],[32.25,'open'],[34.87,'grid'],
 [38.32,'look',1.40],[40.02,'look',2.92,1.40],[42.02,'look',null,2.92],[44.22,'pin2',1.38],[45.83,'pin2',null,1.38],[48.6,'record'],[52.70,'history',1.42],[54.53,'history',null,1.42],[57.65,'close3']];
export const reels=[[0,'frame2',1.10],[1.11,'frame2',null,1.40],[2.35,'dropin'],[3.70,'name2'],[5.55,'memory'],[9.40,'price'],[13.65,'record',1.36],[16.2,'close3']];
const voice='EST9Ui6982FZPSi7gCHi';
async function request(id,endpoint,units,reserve,body,json){
 const events=fs.existsSync(ledger)?fs.readFileSync(ledger,'utf8').trim().split(/\r?\n/).filter(Boolean).map(x=>JSON.parse(x)):[];
 const entries=new Map(events.map(e=>[e.attempt,e]));
 const used=[...entries.values()].reduce((s,e)=>s+(e.credits??e.reserve),0);
 if(used+reserve>1000)throw Error('Credit ceiling reached');
 const attempt=entries.size+1;
 const entry={attempt,id,endpoint,units,reserve};
 const log=e=>fs.appendFileSync(ledger,JSON.stringify(e)+'\n');
 if(!process.env.ELEVENLABS_API_KEY)throw Error('Missing ElevenLabs credential');
 log({...entry,status:'reserved'});
 const response=await fetch('https://api.elevenlabs.io'+endpoint,{method:'POST',headers:{'xi-api-key':process.env.ELEVENLABS_API_KEY,...(json?{'content-type':'application/json'}:{})},body:json?JSON.stringify(body):body});
 const h=response.headers.get('character-cost');
 log({...entry,status:response.status,credits:h===null?null:Number(h),request:response.headers.get('request-id')});
 if(!response.ok)throw Error('ElevenLabs '+response.status+' '+(await response.text()).slice(0,200));
 return response.json();
}
if(process.argv[1] && path.resolve(process.argv[1])===fileURLToPath(import.meta.url)){
 if(process.argv[2]==='speak'){
  for(const [id,text] of lines){
   const file=path.join(takes,id+'.mp3');if(fs.existsSync(file))continue;
   const j=await request(id,'/v1/text-to-speech/'+voice+'/with-timestamps?output_format=mp3_44100_128',text.length+' characters',text.length+3,{text,model_id:'eleven_v4'},true);
   fs.writeFileSync(path.join(takes,id+'.json'),JSON.stringify({text,alignment:j.alignment}));
   fs.writeFileSync(file,Buffer.from(j.audio_base64,'base64'));console.log(id);
  }
 }else if(process.argv[2]==='verify'){
  const cut=process.argv[3];if(!['main','reels'].includes(cut))throw Error('Unknown edit');
  const movie=path.join(dir,'../renders/screencut-'+cut+'.mp4');
  const duration=Number(execFileSync('ffprobe',['-v','error','-show_entries','format=duration','-of','csv=p=0',movie],{encoding:'utf8'}).trim());
  const flac=path.join(takes,cut+'.flac');execFileSync('ffmpeg',['-loglevel','error','-y','-i',movie,'-vn','-ar','16000','-ac','1',flac]);
  const body=new FormData();body.set('model_id','scribe_v3');body.set('language_code','eng');body.set('tag_audio_events','false');body.set('file',new Blob([fs.readFileSync(flac)]),cut+'.flac');
  const j=await request(cut,'/v1/speech-to-text',duration+' seconds',Math.ceil(duration),body,false);
  fs.writeFileSync(path.join(dir,cut+'-transcript.json'),JSON.stringify({text:j.text,words:j.words.filter(w=>w.type==='word').map(({text,start,end})=>({text,start,end}))},null,2)+'\n');console.log(j.text);
 }
}
export {lines};
