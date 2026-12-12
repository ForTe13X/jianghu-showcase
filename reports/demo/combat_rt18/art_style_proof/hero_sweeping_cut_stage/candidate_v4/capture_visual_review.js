// Browser playback observation, not an automated test suite.
const { chromium } = require('playwright');
const fs = require('fs');
const path = require('path');
const { pathToFileURL } = require('url');

(async () => {
  const here = __dirname;
  const browser = await chromium.launch({
    executablePath: 'C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe',
    headless: true,
    args: ['--allow-file-access-from-files'],
  });
  const page = await browser.newPage({viewport:{width:1050,height:820},deviceScaleFactor:1});
  await page.goto(pathToFileURL(path.join(here,'REVIEW.html')).href);
  await page.waitForFunction(()=>window.reviewState && document.getElementById('frame').naturalWidth === 48);
  const transitions = await page.evaluate(()=>new Promise(resolve=>{
    const entries=[]; let previous=-1;
    function observe(now) {
      const s=window.reviewState;
      if (s && s.frame!==previous) { entries.push({frame:s.frame,phase:s.phase,browser_time_ms:Math.round(now),cycle_elapsed_ms:Math.round(s.elapsed_ms)}); previous=s.frame; }
      if (entries.length>=19) resolve(entries); else requestAnimationFrame(observe);
    }
    requestAnimationFrame(observe);
  }));
  const captures=[];
  for (let index=0; index<9; index++) {
    const state=await page.evaluate(target=>new Promise(resolve=>{
      function freeze() {
        if (window.reviewState.frame===target) {document.getElementById('toggle').click(); resolve({...window.reviewState});}
        else requestAnimationFrame(freeze);
      }
      requestAnimationFrame(freeze);
    }),index);
    const file=`playback_frame_${String(index).padStart(2,'0')}.png`;
    await page.screenshot({path:path.join(here,file),fullPage:true});
    captures.push({file,...state});
    await page.locator('#toggle').click();
  }
  fs.writeFileSync(path.join(here,'playback_observation.json'),JSON.stringify({browser:'Microsoft Edge headless',method:'Live requestAnimationFrame playback of exported 48px PNGs at GIF frame durations; target frame paused in the browser before each screenshot',transitions,captures},null,2)+'\n');
  await browser.close();
})().catch(error=>{console.error(error);process.exitCode=1;});
