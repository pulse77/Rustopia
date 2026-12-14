"""Analyze complete JSONL records; safe to run while sampler appends its tail."""
import json
import math
from pathlib import Path
import statistics

source=Path(__file__).with_name('native-particles-repeat.jsonl')
rows=[]
for line in source.read_text().splitlines():
    try:
        rows.append(json.loads(line))
    except json.JSONDecodeError:
        pass
samples=[r for r in rows if r.get('kind')=='sample']
puffs=[p for r in samples for p in r['known_active'] if p['type']==1]
water=[p for r in samples for p in r['known_active'] if p['type']==35]
previous={}
bursts=[]
initial_speeds=[]
gravity=[]
dx_errors=[]
water_frames=set()
water_scales=set()
water_aux=set()
puff_rotation_errors=[]
water_angle_errors=[]
birth_offsets=[]
for r in samples:
    new=[]
    current={p['slot']:p for p in r['known_active']}
    for slot,p in current.items():
        q=previous.get(slot)
        if q is None or q['type'] != p['type'] or p['remaining']>q['remaining']+0.01:
            new.append(p)
            if p['type']==35:
                age=1-p['remaining']
                initial_v=[p['velocity'][0],p['velocity'][1]-120*age]
                # Each first sample is after exactly one native17ms update.
                origin=[p['position'][axis]-initial_v[axis]*age for axis in (0,1)]
                center=[round((v-16)/32)*32+16 for v in origin]
                birth_offsets.extend(origin[axis]-center[axis] for axis in (0,1))
        elif p['type']==1 and q['type']==1:
            dt=q['remaining']-p['remaining']
            error=((p['angle']-q['angle']-360*dt+180)%360)-180
            puff_rotation_errors.append(abs(error))
        if p['type']==35:
            age=1-p['remaining']
            initial_speeds.append(math.hypot(p['velocity'][0],p['velocity'][1]-120*age))
            water_frames.add(p['frame'])
            water_scales.add(p['scale'])
            water_aux.add(p['aux'])
            angle=math.degrees(math.atan2(p['velocity'][1],p['velocity'][0]))
            water_angle_errors.append(abs(((p['angle']-angle+180)%360)-180))
            if q and q['type']==35:
                dt=q['remaining']-p['remaining']
                if 0<dt<0.1:
                    gravity.append((p['velocity'][1]-q['velocity'][1])/dt)
                    dx_errors.append(abs(p['position'][0]-q['position'][0]-q['velocity'][0]*dt))
    if new:
        bursts.append({'utc':r['utc'],'selected':r['selected'],'new_types':{t:sum(p['type']==t for p in new) for t in (1,35)},'new_remaining':[p['remaining'] for p in new],'water_live':sum(p['type']==35 for p in current.values()),'positions':[p['position'] for p in new]})
    previous=current
def stats(v):
    return {'count':len(v),'min':min(v),'max':max(v),'mean':statistics.mean(v),'median':statistics.median(v)} if v else None
report={
 'source':str(source.name),'complete_records':len(rows),'sample_count':len(samples),
 'first_utc':rows[0].get('utc'),'last_utc':rows[-1].get('utc'),
 'puff_observations':len(puffs),'water_observations':len(water),
 'max_puff_live':max(sum(p['type']==1 for p in r['known_active']) for r in samples),
 'max_water_live':max(sum(p['type']==35 for p in r['known_active']) for r in samples),
 'puff_scales':sorted({p['scale'] for p in puffs}),
 'puff_frame_mismatches':sum(p['frame'] != max(0,min(8,8-int(p['remaining']*16))) for p in puffs),
 'puff_velocity_values':sorted({tuple(p['velocity']) for p in puffs}),
 'puff_remaining':stats([p['remaining'] for p in puffs]),
 'water_initial_speed':stats(initial_speeds),'water_gravity':stats(gravity),
 'puff_rotation_abs_error':stats(puff_rotation_errors),
 'water_angle_abs_error':stats(water_angle_errors),'water_birth_jitter':stats(birth_offsets),
 'water_horizontal_integration_abs_error':stats(dx_errors),
 'water_frames':sorted(water_frames),'water_scales':sorted(water_scales),'water_aux':sorted(water_aux),
 'water_remaining':stats([p['remaining'] for p in water]),
 'priorities':sorted({p['priority'] for p in puffs+water}),
 'bursts':bursts,
}
destination=source.with_name('animation-live-numeric-checks.json')
destination.write_text(json.dumps(report,indent=2))
print(json.dumps({k:v for k,v in report.items() if k!='bursts'},indent=2))
print('bursts',json.dumps(bursts,indent=2))
