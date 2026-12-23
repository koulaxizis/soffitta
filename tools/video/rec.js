// Step 3: node tools/video/rec.js <el|en> <h|v>  → work/soffitta-<16x9|9x16>-<lang>-silent.mp4 (30 fps, 30 s).
const {chromium}=require('playwright');const fs=require('fs');const path=require('path');process.chdir(path.join(__dirname,'work'));const {spawn}=require('child_process');
const [lang,o]=process.argv.slice(2);const W=o==='h'?1280:720,H=o==='h'?720:1280;const FPS=30,N=30*FPS;
const tg=fs.readFileSync('targets.json','utf8');
(async()=>{const b=await chromium.launch();const p=await b.newPage({viewport:{width:W,height:H},deviceScaleFactor:1});
await p.goto('file://'+path.join(process.cwd(),'film.html')+'?lang='+lang+'&o='+o+'&tg='+encodeURIComponent(tg));await p.waitForTimeout(800);
const ff=spawn('ffmpeg',['-y','-loglevel','error','-f','image2pipe','-framerate',String(FPS),'-i','-','-c:v','libx264','-pix_fmt','yuv420p','-crf','20','-preset','medium',`soffitta-${o==='h'?'16x9':'9x16'}-${lang}-silent.mp4`]);
for(let f=0;f<N;f++){await p.evaluate(t=>render(t),f/FPS);const buf=await p.screenshot({type:'png'});if(!ff.stdin.write(buf))await new Promise(r=>ff.stdin.once('drain',r));}
ff.stdin.end();await new Promise(r=>ff.on('close',r));await b.close();console.log('done',lang,o);})();
