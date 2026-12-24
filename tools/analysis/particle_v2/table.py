# SPDX-License-Identifier: MIT
"""Writes client/src/particle_v2/kinds.txt from the 5.63 image: python -I table.py OUT [WORKERS]
(environment: see trace.py). Every kind runs twice with different sample values; a kind whose two
results differ depends on something the tracer does not know and is reported.

Format: one line a kind, all tokens separated by spaces, numbers decimal.
  KIND node | node          what Init sets, then what every particle gets
  node = item* branch?
  $ expr                    a value used more than once: t0, t1, ..
  R lo hi / I lo hi         the next random number r0, r1, ..: a float, or an integer below hi
  name= expr                one field
  frames= n x y ..          cells of the sheet
  sheet= file size          size is one cell's pixels; sheet* file columns rows divides the sheet
  curve= field keys (t value*)..
  add= kind x y angle sound n (name= expr)*n    another emitter; follow= k: it follows the particle
  sine= direction frequency x y offset amplitude, to_target= x y
  ? cond ( node ) ( node )  if and else
  # value n (v ( node ))*n  choice by an integer; the last also stands for any other value
Expressions are in prefix notation.
"""
import os,sys,struct,signal,time,multiprocessing as mp
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
import trace as T
from trace import PT,EM,EMPOOL,fv

LAST=0x71a
F,I_='f','i'
P={0x60:('pivot.x',F),0x64:('pivot.y',F),0x84:('velocity.x',F),0x88:('velocity.y',F),0x8c:('velocity_to.x',F),0x90:('velocity_to.y',F),
0xa4:('angle',F),0xa8:('angle_to',F),0xbc:('spin',F),0xc0:('spin_to',F),0xe4:('frame_time',F),0xe8:('frame_wait',F),
0xf0:('scale.x',F),0xf4:('scale.y',F),0xf8:('scale_to.x',F),0xfc:('scale_to.y',F),0x10c:('scale_from',F),0x110:('scale_until',F),
0x118:('alpha',F),0x11c:('alpha_to',F),0x120:('alpha_mid',F),0x128:('alpha_from',F),0x12c:('alpha_until',F),0x130:('hidden_until',F),
0x158:('red',F),0x15c:('green',F),0x160:('blue',F),0x164:('red_to',F),0x168:('green_to',F),0x16c:('blue_to',F),0x174:('gravity.x',F),0x178:('gravity.y',F),
0x180:('turned',F),0x188:('blend',I_),0x190:('pulse_scale.x',F),0x194:('pulse_scale.y',F),0x19c:('pulse_alpha_min',F),0x1a4:('pulse_red',F),0x1a8:('pulse_green',F),0x1ac:('pulse_blue',F),
0x1b0:('pulse_ms',I_),0x1b8:('life',F),0x1bc:('at.x',F),0x1c0:('at.y',F),0x1c4:('target.x',F),0x1c8:('target.y',F),0x1cc:('offset.x',F),0x1d0:('offset.y',F),
0x1e4:('then',I_),0x1e8:('then_scale.x',F),0x1ec:('then_scale.y',F),0x1f4:('then_start.x',F),0x1f8:('then_start.y',F),0x200:('then_target.x',F),0x204:('then_target.y',F),0x20c:('then_variant_id',I_),
0x218:('directions',I_),0x220:('orbit.x',F),0x224:('orbit.y',F),0x228:('orbit_time',F),0x22c:('orbit_scale',F),0x230:('orbit_start',F),0x234:('orbit_skew',F),
0x284:('parent_offset.x',F),0x288:('parent_offset.y',F),0x2a8:('align',I_)}
# words that hold up to four flags
FLAGS={0xa0:['velocity_changes'],0xb8:['angle_changes'],0xd0:['spin_changes'],0xec:['frames_repeat'],0x108:['scale_changes','scale_returns'],0x114:['alpha_by_way'],
0x124:['alpha_changes','alpha_returns','alpha_for_a_time'],0x170:['color_changes'],0x17c:['falls','points_ahead'],0x184:['flip_x','flip_y'],0x18c:['pulses_scale'],0x198:['pulses_alpha'],0x1a0:['pulses_color'],
0x1b4:['rainbow'],0x1e0:['then_used','then_at_end'],0x1f0:['then_sound','then_has_start'],0x1fc:['then_has_target'],0x208:['then_has_variant'],
0x210:['then_angle','behind','ordered','on_screen'],0x214:['by_direction'],0x21c:['direction_flips','direction_spins','frame_moves','beam'],0x238:['orbits','homing','smooth'],0x28c:['velocity_with_emitter','angle_with_emitter','scale_with_emitter']}
# Overwritten by every Update (0x1c), or of no effect on what is drawn; 0x278 and 0x290 are below.
UNUSED={0x1c,0x40,0x80,0xd8,0xdc,0xe0,0x1d8,0x1dc,0x248,0x24c,0x250,0x254,0x258,0x25c,0x260,0x264,0x268,0x26c,0x270,0x274,0x278,0x27c,0x2a0,0x2a4,0x290}
V={0x88:('pos.x',F),0x8c:('pos.y',F),0x90:('off.x',F),0x94:('off.y',F),0x98:('angle',F),0xa0:('num',I_),0xa4:('max',I_),0xa8:('inf',I_),0xac:('life',F),0xb0:('inflife',I_),0xb8:('every',F),0xbc:('min',F),0xc0:('maxi',F),0xc4:('rnd',I_),
0xc8:('tint.r',F),0xcc:('tint.g',F),0xd0:('tint.b',F),0xd4:('per',I_),0xd8:('target.x',F),0xdc:('target.y',F),0xe0:('scale.x',F),0xe4:('scale.y',F),0xe8:('variant',I_),0x100:('delay',F),0x108:('frame.x',I_),0x10c:('frame.y',I_),0x114:('net',I_),0x120:('count',I_)}
INIT={'ox':('off.x',0),'oy':('off.y',0),'angle':('angle',('v','angle')),'num':('num',0),'max':('max',0),'inf':('inf',0),'life':('life',0),'inflife':('inflife',0),'timer':('timer',0),'every':('every',0),'min':('min',0),'maxi':('maxi',0),'rnd':('rnd',0),
'tr':('tint.r',1),'tg':('tint.g',1),'tb':('tint.b',1),'per':('per',1),'tx':('target.x',0),'ty':('target.y',0),'sx':('scale.x',1),'sy':('scale.y',1),'variant':('variant',0),'v_ec':('speed.x',0),'v_f0':('speed.y',0),'check':('check',0),'speedup':('speedup',0),'speedv':('speedv',1),'delay':('delay',0),
'toggle':('toggle',0),'v105':('v105',0),'v108':('frame.x',0),'v10c':('frame.y',0),'v110':('blend',0),'net':('net',0),'elapsed':('elapsed',0),'left':('left',0),'prio':('prio',1)}
CURVES={(0x84,2):'velocity',(0x84,1):'velocity.x',(0xa4,1):'angle',(0xbc,1):'spin',(0xf0,2):'scale',(0x118,1):'alpha',(0x1bc,2):'at'}
SINE,TO_TARGET=0x1409d66c0,0x1409d67e0

def raw(v,t):
    if t==F: return ('f',T.b2f(v))
    return ('i',v-(1<<32) if v>>31 else v)
def words(s,base,end):
    """(expression or raw word) at each written word, bytes apart where they were written apart"""
    out={}
    cur=bytes(s.uc.mem_read(base,end))
    for k in range(0,end,4): out[k]=(s.mem.get(base+k),int.from_bytes(cur[k:k+4],'little'),cur[k:k+4])
    return out
def fields(s):
    now=words(s,PT,0x320); out={}
    for k,(m,r,b) in now.items():
        old=s.basemem.get(k); rold=s.base[k:k+4]
        if k in FLAGS:
            for j,n in enumerate(FLAGS[k]):
                e=s.mem.get(PT+k+j); o=s.basemem.get(k+j)
                if e is not None and e[1]>1 and j==0 and e!=o: raise Exception('wide flag %x'%k)
                if e is not None and e!=o: out[n]=e[0]
                elif e is None and (o is not None or b[j]!=rold[j]): out[n]=('i',b[j])
            if any(b[j]!=rold[j] for j in range(len(FLAGS[k]),4)): raise Exception('unknown flag %x'%k)
            continue
        if m is not None: v=m[0] if m!=old else None
        else:
            if k in P and P[k][1]==F and r==0x80000000: r,b=0,bytes(4)
            v=r if old is not None or b!=rold else None
        if v is None or k in UNUSED: continue
        if k not in P:
            if k==0x3c: continue
            raise Exception('unknown field %x'%k)
        n,t=P[k]; out[n]=v if isinstance(v,tuple) else raw(v,t)
    if s.uc.mem_read(PT+0x278,8)!=s.base[0x278:0x280]: out['free']=('i',1)
    return out
def emitter(s):
    out={}
    for k,(m,r,b) in words(s,EM,0x348).items():
        if k<0x80: continue
        old=s.ebmem.get(k)
        if m is not None:
            if m==old: continue
            v=m[0]
        elif old is not None or b!=s.ebase[k:k+4]: v=r
        else: continue
        n,t=V[k]; out['emitter.'+n]=v if isinstance(v,tuple) else raw(v,t)
    return out
def leaf(s):
    """all that one path does, as {name: value}"""
    out=fields(s); out.update(emitter(s)); rd=lambda a,n:int.from_bytes(s.uc.mem_read(a,n),'little')
    n,p=rd(PT+0xe0,4),rd(PT+0xd8,8); fr=[]
    if n>64: raise Exception('frames')
    for j in range(max(1,n)):
        x=[s.getm(p+8*j+q,4) or T.I(rd(p+8*j+q,4)) for q in(0,4)]; fr.append(tuple(x))
    if n>1 or fr!=[(('i',0),('i',0))]: out['frames']=('frames',tuple(fr))
    if s.tex:
        t=s.tex
        if t[1]=='grid': out['sheet']=('grid',t[0],t[2],t[3])
        else:
            if t[1][0]!='i': raise Exception('sheet')
            out['sheet']=('sheet',t[0],t[1])
    for q,(tg,n,ks) in enumerate(s.curves):
        if tg[0]!='P': raise Exception('curve')
        out['curve%d'%q]=('curve',CURVES[(tg[1],n)],tuple(ks))
    for q,a in enumerate(s.adds):
        w=[]
        for k,(m,r,b) in words(s,EMPOOL+0x358*q,0x358).items():
            if k<0x80 or (m is None and r==0): continue
            n,t=V[k]; w.append((n,m[0] if m is not None else raw(r,t)))
        out['add%d'%q]=('add',a['kind'],a['pos'][0],a['pos'][1],a['angle'] or ('f',0.),a['sound'],tuple(w))
    sec=rd(PT+0x1d8,8)
    if sec: out['follow']=('i',(sec-EMPOOL)//0x358)
    b,e=rd(PT+0x260,8),rd(PT+0x268,8)
    for q in range((e-b)//16):
        o=rd(b+16*q,8); t=rd(rd(o,8)+8,8)
        g=lambda k:s.getm(o+k,4) or T.F(rd(o+k,4))
        if t==SINE: out['motion%d'%q]=('sine=',)+tuple(g(k) for k in(8,0xc,0x10,0x14,0x18,0x1c))
        elif t==TO_TARGET: out['motion%d'%q]=('to_target=',g(8),g(0xc))
        else: raise Exception('motion')
    return out
def init(s):
    out={}
    for k,v in s.vars.items():
        n,d=INIT[k]
        if v==d: continue
        out[n]=v if isinstance(v,tuple) else ('f',T.r32(v)) if isinstance(v,float) else ('i',int(v))
    return out

def names(v):
    if isinstance(v,T.E): return fv(v)
    if isinstance(v,tuple):
        if len(v)==2 and v[0]=='v': return {v[1]}
        r=set()
        for x in v: r|=names(x)
        return r
    return set()
def tree(ps,d,drawn,have):
    """ps: (path, draws, leaf); a node with everything the paths share as early as it is known"""
    n=min(len(p[1]) for p in ps); k=drawn
    while k<n and all(p[1][k]==ps[0][1][k] for p in ps): k+=1
    draws=ps[0][1][drawn:k]; known=lambda v:all(not(x[0]=='r' and x[1:].isdigit()) or int(x[1:])<k for x in names(v))
    same={a:v for a,v in ps[0][2].items() if a not in have and known(v) and all(p[2].get(a)==v for p in ps)}
    have=have|set(same); node=[list(draws),same,None]
    if len(ps)==1:
        if set(ps[0][2])-have: raise Exception('late value')
        return node
    s=ps[0][0][d]
    if s[0]=='if':
        g=[[p for p in ps if p[0][d][2]==b] for b in(True,False)]
        if not g[1] or not g[0]: 
            r=tree(ps,d+1,k,have)
        else:
            a,b=(tree(x,d+1,k,have) for x in g)
            if a==b: r=a
            else: node[2]=('?',s[1],a,b); return node
    else:
        vs=[]
        for p in ps:
            if p[0][d][2] not in vs: vs.append(p[0][d][2])
        bs=[(v,tree([p for p in ps if p[0][d][2]==v],d+1,k,have)) for v in vs]
        if all(b[1]==bs[0][1] for b in bs): r=bs[0][1]
        else: node[2]=('#',s[1],bs); return node
    return [node[0]+r[0],{**same,**r[1]},r[2]]
def num(x):
    if isinstance(x,float):
        if x!=x or abs(x)==float('inf'): return '0'
        x=T.b2f(T.f2b(x)) if abs(x)<3e38 else x
        if x==int(x) and abs(x)<1e9: return str(int(x))
        for q in range(1,10):
            r='%.*g'%(q,x)
            if T.f2b(float(r))==T.f2b(x): return r[1:] if r.startswith('0.') else '-'+r[2:] if r.startswith('-0.') else r
    return str(int(x))
N={'fadd':'+','iadd':'+','fsub':'-','isub':'-','fmul':'*','imul':'*','fdiv':'/','i2f':'','f2i':'int','iand':'&','ixor':'^','isar':'>>','ishr':'>>>','ishl':'<<','idiv':'div','irem':'rem','spulse':'pulse'}
def ex(e,known):
    if e in known: return [known[e]]
    if e[0]=='v': return [e[1]]
    if e[0] in('f','i'): return [num(e[1])]
    o=N.get(e[0],e[0]); r=[o] if o else []
    for x in e[1:]: r+=ex(x,known)
    return r
def shared(exprs,known):
    """subexpressions used more than once, innermost first"""
    n={}; order=[]
    def go(e):
        if not isinstance(e,T.E) or e in known: return
        n[e]=n.get(e,0)+1
        if n[e]==1:
            for x in e[1:]: go(x)
            order.append(e)
    for e in exprs: go(e)
    return [e for e in order if n[e]>1 and e[0]!='i2f']
def text(node,known={}):
    out=[]; vals=node[1].items(); b=node[2]; top=[]
    for r,t,a,z in node[0]: out+=['R' if t=='F' else 'I']+ex(a,known)+ex(z,known)
    def walk(v):
        if isinstance(v,T.E) : top.append(v)
        elif isinstance(v,tuple):
            for x in v: walk(x)
    for k,v in vals: walk(v)
    if b and b[0]=='?': walk(b[1])
    known=dict(known)
    for e in shared(top,known): out+=['$']+ex(e,known); known[e]='t%d'%len(known)
    X=lambda e:ex(e,known)
    for k,v in vals:
        if v[0]=='frames': out+=['frames=',str(len(v[1]))]+[y for f in v[1] for x in f for y in X(x)]
        elif v[0]=='sheet': out+=['sheet=',v[1]]+X(v[2])
        elif v[0]=='grid': out+=['sheet*',v[1]]+X(v[2])+X(v[3])
        elif v[0]=='curve': out+=['curve=',v[1],str(len(v[2]))]+[y for q in v[2] for x in q for y in X(x)]
        elif v[0]=='add': out+=['add=']+X(v[1])+X(v[2])+X(v[3])+X(v[4])+[str(v[5]),str(len(v[6]))]+[y for n,x in v[6] for y in [n+'=']+X(x)]
        elif v[0] in('sine=','to_target='): out+=[v[0]]+[y for x in v[1:] for y in X(x)]
        else: out+=[k+'=']+X(v)
    if b and b[0]=='?': out+=['?']+X(b[1])+['(']+text(b[2],known)+[')','(']+text(b[3],known)+[')']
    elif b: out+=['#',b[1],str(len(b[2]))]+[y for v,n in b[2] for y in [str(v),'(']+text(n,known)+[')']]
    return out

LIMIT=3000
def line(kind,seed):
    T.SEED[:]=seed; s=TR[0]; s.kind=kind; pre=[]; ps=[]; ini=[]; warn=set()
    while True:
        ok=s.one(pre); warn|=set(s.warns)
        if not ok: return None,warn|{str(s.stop)}
        dr=[(r,t,a,b) for r,t,a,b in s.rand]
        ps.append((list(s.path),dr,leaf(s))); ini.append((list(s.path[:s.initpath]),dr[:s.initrand],init(s)))
        t=s.taken
        while t and t[-1][0]+1>=t[-1][1]: t=t[:-1]
        if not t: break
        pre=[k for k,_ in t[:-1]]+[t[-1][0]+1]
        if len(ps)>=LIMIT: return None,{'more than %d paths'%LIMIT}
    u=[]
    for x in ini:
        if x not in u: u.append(x)
    return ' '.join(['%d'%kind]+text(tree(u,0,0,frozenset()))+['|']+text(tree(ps,0,0,frozenset()))),warn
TR=[None]
def job(kind):
    if TR[0] is None: TR[0]=T.Tr(kind)
    r=[]
    for seed in((.4,0),(.7,1)):
        try: r.append(line(kind,seed))
        except Exception as e: r.append((None,{repr(e)}))
    a,b=r; w=set(a[1])
    if a[0] and a[0]!=b[0]: w.add('depends on the sample')
    return kind,a[0],sorted(w)
if __name__=='__main__':
    out=sys.argv[1]; n=int(sys.argv[2]) if len(sys.argv)>2 else 8; got={}
    with mp.Pool(n,maxtasksperchild=40) as p:
        for k,l,w in p.imap_unordered(job,range(1,LAST+1)):
            print('.',hex(k),file=sys.stderr,flush=True)
            if l: got[k]=l
            if w or not l: print(hex(k),'' if l else 'LEFT OUT',w,flush=True)
    with open(out,'w') as f:
        f.write('# Growtopia 5.63 particle kinds, written by tools/analysis/particle_v2/table.py. Do not edit.\n')
        for k in sorted(got): f.write(got[k]+'\n')
    print(len(got),'kinds')
