import os,subprocess,itertools,pathlib,concurrent.futures,argparse
ap=argparse.ArgumentParser(description='Run the matched rank-level campaign matrix');ap.add_argument('--binary',type=pathlib.Path,default=pathlib.Path('target/release/examples/balance_campaign'));ap.add_argument('--output',type=pathlib.Path,required=True);ap.add_argument('--workers',type=int,default=4);ap.add_argument('--design',choices=['quick','baseline','candidate','holdout'],default='baseline');ap.add_argument('--difficulties',default='0,1,2');args=ap.parse_args();out=args.output;out.mkdir(parents=True,exist_ok=True);bin=args.binary.resolve()
tasks=[]
if args.design=='quick':
 for d,a,m in itertools.product(range(3),[0,3],[0,2]):
  tasks.append(('reference',d,a,m,29100,2,'14,23','0,1',350,False))
elif args.design=='baseline':
 # independent seed block; same seeds for the four workshop modes.
 for d,a,m in itertools.product(range(3),[0,3],range(4)):
  tasks.append(('reference',d,a,m,29100,4,'14,15,23,22','0,1',350,False))
 # Human timing profiles (manual, where timing actually matters).
 for p,d,m in itertools.product(['novice','average'],range(3),[0,1,2]):
  tasks.append((p,d,0,m,29100,2,'14,23','0,1',350,False))
 # Strict single-vehicle case and rank ceiling/perk comparison.
 for d,m in itertools.product(range(3),[0,1,2]):
  tasks.append(('reference',d,0,m,30100,2,'14,23','0,1',450,True))
 for d,m in itertools.product([1,2],[0,1,2]):
  tasks.append(('reference',d,0,m,31100,3,'23,24,25,29','0,1',450,False))
elif args.design=='candidate':
 for d,a,m in itertools.product([1,2],[0,3],range(4)):
  tasks.append(('reference',d,a,m,29100,4,'14,15,23','0,1',350,False))
else:
 for d,m in itertools.product([1,2],range(4)):
  tasks.append(('reference',d,0,m,32100,4,'14,15,23','0,1',350,False))

def run(t):
 p,d,a,m,start,count,policies,metas,lim,one=t
 name=f'{p}-d{d}-a{a}-m{m}-s{start}'+('-one' if one else '')
 env=dict(os.environ,BALANCE_DIFFICULTIES=str(d),BALANCE_ASSISTS=str(a),BALANCE_WORKSHOP_MODES=str(m),BALANCE_METAS=metas,BALANCE_RACE_LIMIT=str(lim),BALANCE_DECISION_LIMIT='5000',BALANCE_DRIVER_PROFILE=p,BALANCE_RANK_TRACE='1')
 if one: env['BALANCE_SINGLE_CAR']='1'
 else: env.pop('BALANCE_SINGLE_CAR',None)
 with (out/(name+'.csv')).open('w') as f,(out/(name+'.trace')).open('w') as e:
  ret=subprocess.run([str(bin),'--workshop',str(count),str(start),policies],stdout=f,stderr=e,env=env)
 if ret.returncode: raise RuntimeError(f'{name}: {ret.returncode}')
 print(name,flush=True)
tasks=[t for t in tasks if t[1] in {int(d) for d in args.difficulties.split(',')}]
with concurrent.futures.ThreadPoolExecutor(max_workers=args.workers) as pool:
 list(pool.map(run,tasks))
