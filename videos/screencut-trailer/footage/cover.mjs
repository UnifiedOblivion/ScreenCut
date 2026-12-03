// Build the 1080x1920 cover on one payoff and screenshot it with headless Chrome. Everything a feed
// shows sits inside the 4:5 crop (y 285 to 1635).
// From the trailer root, after film2.ps1 -Take cover: node footage/cover.mjs
import fs from 'node:fs';
import path from 'node:path';
import {execFileSync} from 'node:child_process';
import {fileURLToPath, pathToFileURL} from 'node:url';
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'..');
const out=path.join(root,'cover');fs.mkdirSync(out,{recursive:true});
// Round 4: the cover must read as a screenshot tool, so it shows ScreenCut's own saved PNG of the sample
// ticket (take r2-cover, 1450 x 1012): an arrow, a box, a highlight, numbered steps, the private details
// covered, and the Dusk background for posting.
const shotDir=path.join(root,'footage/takes/r2-cover');
const saved=fs.readdirSync(shotDir).filter(f=>f.endsWith('.png')).sort().at(-1);
fs.copyFileSync(path.join(shotDir,saved),path.join(out,'ticket.png'));
const icon=fs.readFileSync(path.resolve(root,'../../assets/icon.svg'),'utf8');
const mark='<svg viewBox="91 91 330 330" xmlns="http://www.w3.org/2000/svg">'+icon.match(/<defs>[\s\S]*?<\/defs>/)[0]+icon.slice(icon.indexOf('<g transform'),icon.lastIndexOf('</svg>'))+'</svg>';
const html=`<!doctype html><html lang="en"><head><meta charset="utf-8"><title>ScreenCut cover</title><style>
@font-face{font-family:Geist;src:url('../assets/geist.woff2') format('woff2');font-weight:100 900}
*{box-sizing:border-box;margin:0}
html,body{width:1080px;height:1920px;overflow:hidden;background:#080a09;color:#f4f6f5;font-family:Geist,Arial,sans-serif;-webkit-font-smoothing:antialiased}
body{background:radial-gradient(ellipse 76% 48% at 55% -12%,#282c2a 0,rgba(26,29,28,.66) 38%,transparent 100%),#080a09}
.ridge{position:absolute;width:1440px;height:510px;left:-145px;top:1560px}
.brand{position:absolute;left:80px;top:330px;display:flex;align-items:center;gap:30px}
.brand svg{width:132px;height:132px;display:block}
.brand b{font-size:132px;font-weight:640;letter-spacing:-.07em;line-height:1}
.line{position:absolute;left:80px;right:80px;top:514px;font-size:46px;white-space:nowrap;font-weight:520;line-height:1.15;letter-spacing:-.03em;color:#d0d4d1}
.shot{position:absolute;left:80px;top:618px;width:920px;border-radius:14px;overflow:hidden;box-shadow:0 18px 48px #000a;outline:1px solid #ffffff28}
.shot img{display:block;width:100%}
.facts{position:absolute;left:80px;right:80px;top:1318px;display:flex;gap:14px;flex-wrap:wrap}
.facts span{font-size:40px;font-weight:600;letter-spacing:-.02em;padding:14px 24px 16px;border-radius:14px;background:#f4f6f5;color:#0a0c0b}
.facts span+span{background:#1b201d;color:#f4f6f5;box-shadow:inset 0 0 0 1.5px #ffffff30}
</style></head><body>
<img class="ridge" src="../assets/ridge1.svg" alt="">
<div class="brand">${mark}<b>ScreenCut</b></div>
<p class="line">Capture it. Mark it up. Share it.</p>
<div class="shot"><img src="ticket.png" alt="A support ticket screenshot marked up in ScreenCut, with its private details covered, on a background"></div>
<div class="facts"><span>Free and open source</span><span>Windows 11</span><span>GitHub</span></div>
</body></html>
`;
const chrome=process.env.CHROME??'C:/Program Files/Google/Chrome/Application/chrome.exe';
const shoot=(name,markup,png)=>{
 const page=path.join(out,name);fs.writeFileSync(page,markup);
 execFileSync(chrome,['--headless=new','--disable-gpu','--hide-scrollbars','--force-device-scale-factor=1','--window-size=1080,1920',
  '--screenshot='+png,pathToFileURL(page).href],{stdio:'ignore'});
 console.log(png);
};
shoot('cover.html',html,path.join(out,'screencut.png'));
// The README's trailer link: the same cover with a play button, at half size for the repository.
// Round 4: the button sits on the ticket's empty space right of the covered rows (image x 942-1296,
// y 462-816), clear of every title and line of text.
const play='<div style="position:absolute;left:678px;top:910px;width:224px;height:224px;border-radius:50%;background:#080a09d9;box-shadow:0 0 0 3px #f4f6f5cc,0 18px 40px #000a">'+
 '<svg viewBox="0 0 24 24" style="position:absolute;left:64px;top:56px;width:112px;height:112px"><path d="M7 4.5v15l12-7.5z" fill="#f4f6f5"/></svg></div>';
shoot('trailer-cover.html',html.replace('</body>',play+'</body>'),path.join(out,'trailer-cover.png'));
const readme=path.resolve(root,'../../.github/assets/trailer-cover.jpg');fs.mkdirSync(path.dirname(readme),{recursive:true});
execFileSync('ffmpeg',['-v','error','-y','-i',path.join(out,'trailer-cover.png'),'-vf','scale=540:960:flags=lanczos','-q:v','3',readme]);
console.log(readme);
