// Step 1 of the Soffitta video: screens and click targets from the tools' real UI (into tools/video/work).
const fs=require('fs'),path=require('path');const {chromium}=require('playwright');
const root=path.resolve(__dirname,'..','..');
const work=path.join(__dirname,'work');fs.mkdirSync(work,{recursive:true});process.chdir(work);
// The film page, fonts and the card pictures go next to the screens made here.
fs.copyFileSync(path.join(__dirname,'film.html'),'film.html');fs.cpSync(path.join(root,'fonts'),'fonts',{recursive:true});
for(const id of ['backup','pdf','qr','snap','pass','focus','hub'])for(const l of ['el','en'])fs.copyFileSync(path.join(root,'shots',`${id}-${l}-light.png`),`${id}-${l}-light.png`);
const src=fs.readFileSync(root+'/tools/make_shots.js','utf8');
const catalog='"{}"';const stub=eval(src.slice(src.indexOf('const stub = `')+13, src.indexOf('`;', src.indexOf('const stub = `'))+1));
(async()=>{const b=await chromium.launch();const out={};
for (const lang of ['el','en']) {
  async function open(id,w,h,useStub){const c=await b.newContext({viewport:{width:w,height:h},deviceScaleFactor:2,bypassCSP:true,colorScheme:'light',locale:lang==='el'?'el-GR':'en-US'});if(useStub)await c.addInitScript(stub);const p=await c.newPage();await p.goto('file://'+root+'/apps/'+id+'/ui/index.html');await p.waitForTimeout(800);await p.addStyleTag({content:'html,body{visibility:visible!important;opacity:1!important}*{transition:none!important;animation:none!important;caret-color:transparent!important}'});return [c,p];}
  const box=async(p,sel)=>{const r=await p.locator(sel).first().boundingBox();return [r.x+r.width/2,r.y+r.height/2];};
  // shutdown
  let [c,p]=await open('shutdown',440,640,true);
  out['shutdown-'+lang]={plus:await box(p,'#plus'),start:await box(p,'#start')};
  await p.screenshot({path:`shutdown-${lang}-0.png`});
  await p.click('#plus');await p.waitForTimeout(100);await p.screenshot({path:`shutdown-${lang}-1.png`});
  await p.click('#plus');await p.waitForTimeout(100);await p.screenshot({path:`shutdown-${lang}-2.png`});
  await c.close();
  // cleaner (its own preview data)
  [c,p]=await open('cleaner',440,720,false);await p.waitForTimeout(600);
  await p.screenshot({path:`cleaner-${lang}-0.png`});
  const cb=p.locator('#list input[type=checkbox]:checked').nth(1);
  const r=await cb.boundingBox();out['cleaner-'+lang]={box:[r.x+r.width/2,r.y+r.height/2]};
  await cb.click({force:true});await p.waitForTimeout(150);await p.screenshot({path:`cleaner-${lang}-1.png`});
  await c.close();
}
fs.writeFileSync('targets.json',JSON.stringify(out));await b.close();console.log(out);})();
