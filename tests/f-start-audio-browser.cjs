const assert = require('node:assert/strict');
const {pathToFileURL} = require('node:url');
const path = require('node:path');
const {chromium} = require('playwright');

(async () => {
  const browser = await chromium.launch({executablePath:process.env.CHROMIUM_PATH,headless:true,
    args:['--autoplay-policy=user-gesture-required']});
  try {
    const page = await browser.newPage({offline:true,reducedMotion:'reduce',viewport:{width:1280,height:720}});
    await page.addInitScript(() => {
      const probe = window.audioProbe = {cues:[], workletAttempts:0};
      window.AudioContext = class extends AudioContext {
        constructor() {
          super();
          probe.context = this;
          // A failed engine worklet should not take the start tree down with it.
          Object.defineProperty(this.audioWorklet,'addModule',{value:async () => {
            ++probe.workletAttempts;
            throw Error('Intentional test worklet failure');
          }});
        }
        createOscillator() {
          const osc = super.createOscillator(), start = osc.start.bind(osc);
          osc.start = (...args) => {
            probe.cues.push([osc.frequency.value, clock]);
            start(...args);
          };
          return osc;
        }
      };
      let next, clock = 100;
      window.requestAnimationFrame = fn => { next=fn; return 1; };
      window.testAdvance = n => {
        for(let i=0;next&&i<n;i++) {
          const fn=next; next=null; fn(clock += 1000/120);
        }
      };
    });
    await page.goto(pathToFileURL(path.resolve(__dirname,'../dist/Drag-Engine-F-Offline.html')).href);
    await page.waitForFunction(() => !document.getElementById('open-create').disabled && document.getElementById('load').textContent === '');
    // Navigate without trusted gestures so staging with E is the first real input.
    await page.evaluate(() => {
      document.getElementById('open-create').click();
      document.getElementById('save-name').value='Start Tree Audio';
      document.getElementById('create-seed').value='123';
      document.getElementById('create-save').requestSubmit();
      document.querySelector('#primary-nav [data-view=map]').click();
      document.querySelector('#route-tree [data-race-id]:enabled').click();
    });
    await page.locator('#stage-dialog').waitFor({state:'visible'});
    assert.equal(await page.evaluate(() => Boolean(window.audioProbe.context)),false);
    await page.keyboard.press('e');
    await page.waitForFunction(() => window.audioProbe.context?.state==='running');
    const { cues, workletAttempts } = await page.evaluate(() => {
      window.testAdvance(450);
      const {cues,workletAttempts}=window.audioProbe;
      return {cues,workletAttempts};
    });
    assert.ok(workletAttempts>0);
    assert.deepEqual(cues.map(([frequency])=>frequency),[560,560,560,980]);
    for (let i=1;i<cues.length;i++) assert.ok(Math.abs(cues[i][1]-cues[i-1][1]-500)<8.4, JSON.stringify(cues));
    assert.equal(await page.locator('#start-tree').getAttribute('data-signal'),'green');
    console.log('Trusted E stages and unlocks audio: three ambers and green play despite failed engine worklet.');
  } finally {
    await browser.close();
  }
})().catch(e=>{console.error(e);process.exitCode=1;});
