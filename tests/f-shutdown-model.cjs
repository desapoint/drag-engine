const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm'),{resolve}=require('node:path');
const script=fs.readFileSync(resolve(__dirname,'../web/f-app.js'),'utf8');
const model=script.slice(script.indexOf('const shutdownDt='),script.indexOf('function beginFinish('));
const {shutdownCar,planShutdown,shutdownStep}=vm.runInNewContext('const clamp01=v=>Math.max(0,Math.min(1,v));'+model+';({shutdownCar,planShutdown,shutdownStep})');
const dt=1/120,goal=198;
function drive(v,grip,health){
  const car=shutdownCar(0,v),plan=planShutdown(car,goal,grip,health);
  const limits=[];
  for(let i=0;car.v>0&&i<7200;i++){
    const prev={...car};
    shutdownStep(car,plan,dt);
    assert(car.x>=prev.x&&car.v<=prev.v,'forward motion and monotonic slowing');
    assert(car.x-prev.x<=prev.v*dt+1e-8,'no snap or teleport');
    assert(car.brake<=plan.gripLimit&&car.brake<=plan.hardware,'braking respects both ceilings');
    assert(car.brake-prev.brake<=3.8*dt+1e-8,'pressure builds at a bounded rate');
    limits.push(car.brake);
  }
  assert.equal(car.v,0);
  assert(limits.at(-1)<1.15,'brake eases off toward walking pace');
  return car;
}
for(const speed of [32,40,48]){
  const normal=drive(speed,.85,.96);
  assert(Math.abs(normal.x-goal)<.45,'normal launch slows to the intended stopping area');
}
const weak=drive(58,.55,.18);
assert(weak.x>goal+35,'fast entry with poor brakes overshoots naturally');
console.log('Jerk-limited brake application, safe overshoot and normal stop position verified.');
