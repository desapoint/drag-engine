const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm'),{resolve}=require('node:path');
const script=fs.readFileSync(resolve(__dirname,'../web/f-app.js'),'utf8');
const model=script.slice(script.indexOf('const shutdownDt='),script.indexOf('function beginFinish('));
const {shutdownCar,planShutdown,shutdownStep,opponentAt,finishReceiptReady,shutdownPlaybackRate}=vm.runInNewContext(
  'const clamp01=v=>Math.max(0,Math.min(1,v)),stripEnd=402.336,finishBoardM=600.336;let rivalRunoff=null;'+
  'const x={de_f_rival_timing:k=>({0:.13,8:20})[k]};'+model+
  ';({shutdownCar,planShutdown,shutdownStep,opponentAt,finishReceiptReady,shutdownPlaybackRate})');
const dt=1/120,goal=198;
assert.equal(shutdownPlaybackRate(0),1);
assert.equal(shutdownPlaybackRate(2),1.5);
let prevRate=1;
for(let age=0;age<2;age+=dt){
  const currentRate=shutdownPlaybackRate(age);
  assert(currentRate>=prevRate&&currentRate<=1.5&&currentRate-prevRate<=.02);
  prevRate=currentRate;
}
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
const before=opponentAt(19.99),beam=opponentAt(20),after=opponentAt(20.01);
assert(before<beam&&beam<after,'rival keeps moving through the beam');
assert(Math.abs((beam-before)-(after-beam))<.07,'beam transition preserves visible pace');
assert(opponentAt(21)>after,'rival rolls out independently');
assert(!finishReceiptReady(true,false),'player is parked but rival has not crossed yet');
assert(!finishReceiptReady(false,true),'rival has crossed but player is still moving');
assert(finishReceiptReady(true,true),'rival crossing is sufficient; its stop is not required');
console.log('Jerk-limited braking, natural overshoot, opponent beam continuity, and receipt gate verified.');
