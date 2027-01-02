# SPDX-License-Identifier: MIT
"""Runs the particle settings of the 5.63 client symbolically, one kind at a time.

It executes ParticleEmitter::Init and SetInitParticleInfo_Part1..4 of a private memory image in
an emulator, keeps the emitter's fields and every random draw as symbols, and follows both sides
of each branch that depends on them. The result is formulas and constants, never code.
Set PARTICLE_IMAGE to the mapped image and PARTICLE_NAMES to the name matches (address, two
columns, name, separated by tabs). Needs capstone and unicorn. See table.py.
"""
import os
import struct,sys,re,collections,math
import capstone
from capstone import x86 as X
from unicorn import *
from unicorn.x86_const import *
B=0x140000000
img=open(os.environ['PARTICLE_IMAGE'],'rb').read()
names={}
for l in open(os.environ['PARTICLE_NAMES']):
    if l[0]!='#':
        p=l.split('\t'); names[int(p[0],16)]=p[2]
md=capstone.Cs(capstone.CS_ARCH_X86,capstone.CS_MODE_64); md.detail=True
STK=0x20000000; HEAP=0x30000000; OBJ=0x40000000; STUB=0x50000000
EM=OBJ+0x1000; EM2=OBJ+0x2000; PT=OBJ+0x4000; PS=OBJ+0x8000; FR=OBJ+0x9000; SURF=OBJ+0x10000; POOL=OBJ+0x20000; EMPOOL=OBJ+0x100000
PARTS=[0x14086ac20,0x1408c8110,0x14091e1c0,0x14096b390]
R64={}
for grp in ['rax eax ax al ah','rbx ebx bx bl bh','rcx ecx cx cl ch','rdx edx dx dl dh','rsi esi si sil','rdi edi di dil','rbp ebp bp bpl','rsp esp sp spl']+['r%d r%dd r%dw r%db'%(n,n,n,n) for n in range(8,16)]:
    g=grp.split()
    for r in g: R64[r]=g[0]
UR={n:getattr(sys.modules[__name__],'UC_X86_REG_'+n.upper()) for n in R64}
UX=[globals()['UC_X86_REG_XMM%d'%i] for i in range(16)]
def f2b(f): return struct.unpack('<I',struct.pack('<f',f))[0]
def b2f(b): return struct.unpack('<f',struct.pack('<I',b&0xffffffff))[0]
def F(b): return ('f',b2f(b))
def I(b): b&=0xffffffff; return ('i',b-(1<<32) if b>>31 else b)
class Fail(Exception): pass
class Tr:
    def __init__(s,kind):
        s.kind=kind; s.uc=Uc(UC_ARCH_X86,UC_MODE_64); uc=s.uc
        size=(len(img)+0xfff)&~0xfff
        uc.mem_map(B,size); uc.mem_write(B,img)
        uc.mem_map(STK,0x100000); uc.mem_map(HEAP,0x400000); uc.mem_map(OBJ,0x200000); uc.mem_map(STUB,0x10000)
        uc.mem_write(STUB,b'\xc3'*0x10000)
        uc.hook_add(UC_HOOK_CODE,s.code)
        uc.hook_add(UC_HOOK_MEM_READ_UNMAPPED|UC_HOOK_MEM_WRITE_UNMAPPED|UC_HOOK_MEM_FETCH_UNMAPPED,s.unm)
        s.cache={}
        T=OBJ+0x1f0000; s.tls=T; uc.reg_write(UC_X86_REG_GS_BASE,T)
    def unm(s,uc,acc,addr,size,val,ud):
        s.warn('UNMAPPED %x from %x'%(addr,uc.reg_read(UC_X86_REG_RIP)))
        s.stop='unmapped'; return False
    def warn(s,m):
        if m not in s.warns: s.warns.append(m)
    # ---- shadows
    def rreg(s,n): return s.reg.get(R64[n])
    def getm(s,a,sz):
        if sz<=4:
            v=s.mem.get(a)
            if v: return v[0] if v[1]>=min(sz,v[1]) else None
            for k in range(a-3,a):
                v=s.mem.get(k)
                if v and k+v[1]>a: s.warn('partial read %x'%s.ip); return None
            return None
        v=s.mem.get(a)
        if v and v[1]==8: return v[0]
        return None
    def setm(s,a,sz,e):
        for k in range(a-7,a+sz):
            v=s.mem.get(k)
            if v and k+v[1]>a: del s.mem[k]
        if e is not None: s.mem[a]=(e,sz)
    def ea(s,i,o):
        m=o.mem; a=m.disp
        for r,sc in((m.base,1),(m.index,m.scale)):
            if r==0: continue
            n=i.reg_name(r)
            if n=='rip': a+=i.address+i.size; continue
            e=s.rreg(n)
            if e is not None: s.concretize(n,e)
            a+=s.uc.reg_read(UR[n])*sc
        return a&0xffffffffffffffff
    def concretize(s,n,e):
        v=s.pick(e)
        if v is None: s.warn('ADDR %x %s'%(s.ip,show(e))); s.partial=True; s.reg.pop(R64[n],None); return
        s.uc.reg_write(UR[R64[n]],v&0xffffffffffffffff); s.reg.pop(R64[n],None)
    def pick(s,e):
        vs=fv(e)
        for r in sorted(vs):
            if r in s.bind: continue
            d=s.dom.get(r)
            if d is None: return None
            if len(d)==1: s.bind[r]=d[0]; continue
            k=s.decide(('sw',r),len(d)); s.path.append(('is',r,d[k],True)); s.dom[r]=[d[k]]; s.bind[r]=d[k]
        v=ev(e,s.bind)
        return int(v)
    def decide(s,what,n):
        i=len(s.taken)
        k=s.prefix[i] if i<len(s.prefix) else 0
        s.taken.append((k,n)); return k
    def branch(s,cond):
        # cond expr -> bool
        vs=fv(cond)
        if all(r in s.bind for r in vs): return bool(ev(cond,s.bind))
        if cond[0] in('>','==','!=') and (cond[2]==('f',0.0) and cond[1][0]=='sqrt' and cond[0]!='>' or cond[1]==('f',0.0) and nonneg(cond[2])): return cond[0]=='!='
        if cond in s.known: return s.known[cond]
        # these loop floor(1 + 3 * min(distance / 128, 1)) times
        if s.kind in(0x288,0x3e5) and cond[0]=='>=' and cond[1][0]=='i' and cond[1][1]>=4: return True
        free=[r for r in vs if r not in s.bind]
        if len(free)==1 and s.dom.get(free[0]) is not None:
            r=free[0]; d=s.dom[r]
            t=[x for x in d if ev(cond,{**s.bind,r:x})]; f=[x for x in d if x not in t]
            if not f: return True
            if not t: return False
            k=s.decide(('br',cond),2)==0; s.dom[r]=t if k else f
        else: k=s.decide(('br',cond),2)==0
        s.known[cond]=k; s.path.append(('if',cond,k)); return k
    def flagcond(s,cc):
        fl=s.flags
        if fl is None: return None
        op,a,b=fl
        if op=='fcmp':
            m={'a':'>','ae':'>=','b':'<','be':'<=','e':'==','ne':'!=','p':None,'np':None}
            if cc not in m: s.warn('fcc %s'%cc); return None
            if m[cc] is None: return ('cb',cc=='np')
            return (m[cc],a,b)
        m={'a':'>','ae':'>=','b':'<','be':'<=','e':'==','ne':'!=','g':'>','ge':'>=','l':'<','le':'<='}
        if op=='icmp':
            if cc=='s': return('<',a,b)
            if cc=='ns': return('>=',a,b)
            if cc in m: 
                if cc in('a','ae','b','be'): return ('u'+m[cc],a,b)
                return (m[cc],a,b)
        s.warn('cc %s %s'%(op,cc)); return None
    # ---- operands
    def opv(s,i,o,sz=None):
        """(expr or None, concrete bits)"""
        sz=sz or o.size
        if o.type==X.X86_OP_IMM: return None,o.imm&((1<<(8*sz))-1)
        if o.type==X.X86_OP_REG:
            n=i.reg_name(o.reg)
            if n.startswith('xmm'):
                k=int(n[3:]); return s.xmm[k][0],s.uc.reg_read(UX[k])&((1<<(8*min(sz,16)))-1)
            return s.rreg(n) if n in R64 else None,s.uc.reg_read(UR[n])
        a=s.ea(i,o)
        try: c=int.from_bytes(s.uc.mem_read(a,sz),'little')
        except UcError: c=0
        return s.getm(a,sz),c
    def setreg(s,n,e):
        r=R64[n]
        if e is None: s.reg.pop(r,None)
        else: s.reg[r]=e
    def dst(s,i,o,e,sz=None):
        if o.type==X.X86_OP_REG:
            n=i.reg_name(o.reg)
            if n.startswith('xmm'): s.xmm[int(n[3:])]=[e,None,None,None]
            else: s.setreg(n,e)
        else: s.setm(s.ea(i,o),sz or o.size,e)
    def ret(s,val=None):
        uc=s.uc; sp=uc.reg_read(UC_X86_REG_RSP); ra=int.from_bytes(uc.mem_read(sp,8),'little')
        uc.reg_write(UC_X86_REG_RSP,sp+8)
        if val is not None: uc.reg_write(UC_X86_REG_RAX,val)
        uc.reg_write(UC_X86_REG_RIP,ra)
    def xarg(s,k): 
        c=s.uc.reg_read(UX[k])&0xffffffff; e=s.xmm[k][0]
        return e if e is not None else F(c)
    def iarg(s,n):
        e=s.rreg(n); return e if e is not None else I(s.uc.reg_read(UR[n]))
    def fret(s,e,conc):
        s.uc.reg_write(UX[0],f2b(conc)); s.xmm[0]=[None if e[0]=='f' else e,None,None,None]
        s.clob(True); s.ret()
    def clob(s,keep0=False):
        for r in('rax','rcx','rdx','r8','r9','r10','r11'): s.reg.pop(r,None)
        for k in range(0 if not keep0 else 1,6): s.xmm[k]=[None]*4
    def string(s,p):
        uc=s.uc; n,cap=struct.unpack('<QQ',uc.mem_read(p+16,16))
        if n>300: return '?'
        q=struct.unpack('<Q',uc.mem_read(p,8))[0] if cap>15 else p
        return uc.mem_read(q,n).decode('latin1')
    def surf(s,name):
        if name not in s.surfs: s.surfs[name]=len(s.surfs); 
        a=SURF+0x100*s.surfs[name]; s.uc.mem_write(a,struct.pack('<Q',SURF+0x8000)); return a
    def alloc(s,n):
        a=s.brk; s.brk+=(n+31)&~15; return a
    def vec(s,p,n=2):
        r=[]
        for k in range(n):
            e=s.getm(p+4*k,4); r.append(e if e is not None else F(int.from_bytes(s.uc.mem_read(p+4*k,4),'little')))
        return tuple(r)
    # ---- calls
    def call(s,a):
        uc=s.uc; R=lambda n:uc.reg_read(UR[n])
        if a==0x1411fe630: s.ret(); return True
        if a in(0x1411fdd20,0x141244a40): v=s.alloc(R('rcx')&0xffffff); s.clob(); s.ret(v); return True
        if a in(0x1411fdd5c,0x1411fe420,0x140048160,0x140066150,0x140ccda00,0x1411fe1d4,0x1400660e0,0x140042360,0x1409ce0a0): s.clob(); s.ret(0); return True
        if a==0x1411fe240: uc.mem_write(R('rcx'),b'\xff'*4); s.clob(); s.ret(0); return True
        if a==0x140d0a480:
            x,y=s.xarg(0),s.xarg(1)
            if x[0]=='f' and y[0]=='f' and x==y: s.fret(x,x[1]); return True
            r='r%d'%len(s.rand); s.rand.append((r,'F',x,y)); c=ev(x,s.conc)*(1-SEED[0])+ev(y,s.conc)*SEED[0]; s.conc[r]=c
            s.fret(('v',r),c); return True
        if a in(0x140d0a440,0x140d0a410):
            if a==0x140d0a440: x,y=s.iarg('ecx'),s.iarg('edx')
            else: x,y=('i',0),s.iarg('ecx')
            r='r%d'%len(s.rand); s.rand.append((r,'I',x,y))
            if x[0]=='i' and y[0]=='i':
                if y[1]-x[1]<=1: s.clob(); s.rand.pop(); s.ret(x[1]&0xffffffff); return True
                if y[1]-x[1]<=400: s.dom[r]=list(range(x[1],y[1]))
            c=int(ev(x,s.conc)); c=min(c+SEED[1],max(c,int(ev(y,s.conc))-1)); c=s.bind.get(r,c); s.conc[r]=c; s.clob(); s.reg['rax']=('v',r); s.ret(c&0xffffffff); return True
        if a in(0x141211800,0x1412111e0,0x141237380,0x141257c70):
            n={0x141211800:'sin',0x1412111e0:'cos',0x141237380:'sqrt',0x141257c70:'sqrt'}[a]; x=s.xarg(0)
            e=mk(n,x); s.fret(e,ev(e,s.conc)); return True
        if a in(0x14086ab10,0x14086a740):
            nm=s.string(R('r8')); w=s.iarg('r9d'); sp=R('rsp'); h=int.from_bytes(uc.mem_read(sp+0x28,4),'little')
            s.tex=(nm,w,h); uc.mem_write(R('rdx')+0x2a0,struct.pack('<Q',s.surf(nm)))
            if a==0x14086a740: s.warn('texture via 14086a740')
            s.clob(); s.ret(0); return True
        if a==0x14086a860: s.tex=('game/gd_dth.rttex',('i',64),64); uc.mem_write(R('rdx')+0x2a0,struct.pack('<Q',s.surf(s.tex[0]))); s.clob(); s.ret(0); return True
        if a==0x1403959f0:
            nm=s.string(R('r8')); o=R('rdx'); q=s.alloc(len(nm)+1); uc.mem_write(q,nm.encode()+b'\0'); uc.mem_write(o,struct.pack('<QQQQ',q,0,len(nm),max(16,len(nm)))); s.clob(); s.ret(o); return True
        if a in(0x140ce11a0,0x140ce1170):
            # A picture that is never divided is one cell (kind 70).
            nm=s.string(R('rdx')); s.tex=s.tex or (nm,'grid',I(1),I(1)); v=s.surf(nm); s.clob(); s.ret(v); return True
        if a==STUB+0x50:
            for n,k in s.surfs.items():
                if SURF+0x100*k==R('rcx'): s.tex=(n,'grid',I(R('rdx')),I(R('r8')))
            s.clob(); s.ret(0); return True
        if a==STUB+0x58:
            for n,k in s.surfs.items():
                if SURF+0x100*k==R('rcx'): s.tex=(n,s.iarg('edx'),R('r8')&0xffffffff)
            s.clob(); s.ret(0); return True
        if a in(0x14003ff90,0x1400400a0,s.V3,s.BC):
            n={0x14003ff90:1,0x1400400a0:2,s.V3:3,s.BC:1}[a]; b,e=struct.unpack('<QQ',uc.mem_read(R('r8'),16)); ks=[]
            for p in range(b,e,4+4*n):
                ks.append(s.vec(p,n+1) if a!=s.BC else (s.vec(p,1)[0],('i',uc.mem_read(p+4,1)[0])))
            t=R('rdx'); t=('P',t-PT) if PT<=t<PT+0x320 else ('X',t)
            s.curves.append((t,n if a!=s.BC else 'b',ks)); s.clob(); s.ret(0); return True
        if a in(0x1409d1650,0x1409d17e0):
            sp=R('rsp'); k=len(s.adds)
            snd=uc.mem_read(sp+0x28,1)[0]
            s.adds.append({'fn':hex(a),'kind':s.iarg('edx'),'pos':s.vec(R('r8')),'angle':s.xarg(3) if a!=0x1409d18c0 else None,'sound':snd,'at':hex(s.ip)})
            if a==0x1409d18c0: s.warn('AddEmitter with callback')
            s.clob(); s.ret(k); return True
        if a in(0x1409d36a0,0x1409d18c0):
            # an emitter started through a handle {slot, generation, kind}
            h=R('rdx'); k=len(s.adds); on=a==0x1409d18c0 or R('r8')&0xff
            if not on: s.warn('emitter switched off'); s.clob(); s.ret(0); return True
            pos=s.vec(R('r9')) if a==0x1409d36a0 else (F(0),F(0))
            s.adds.append({'fn':hex(a),'kind':('i',int.from_bytes(uc.mem_read(h+8,4),'little')),'pos':pos,'angle':F(0) if a==0x1409d36a0 else None,'sound':0,'at':hex(s.ip)})
            uc.mem_write(h,struct.pack('<I',k)); s.setm(h,4,None)
            f=int.from_bytes(uc.mem_read(R('rsp')+0x28,8),'little') if a==0x1409d36a0 else 0
            if s.callback(f,k): return True
            s.clob(); s.ret(k); return True
        if a==0x1409d3b60:
            k=int.from_bytes(uc.mem_read(R('rdx'),4),'little')
            if s.callback(R('r8'),k): return True
            s.warn('no callback'); s.clob(); s.ret(0); return True
        if a in(0x140862a30,0x1403fd390):
            # paintball colours by item (the callers all pass true), and the rainbow colour of now
            e=mk('paint',s.iarg('ecx')) if a==0x140862a30 else mk('rainbow',s.iarg('ecx'))
            if a==0x140862a30 and not R('rdx')&0xff: s.warn('paint false')
            s.clob(); s.reg['rax']=e; s.ret(0x44332211); return True
        if a==0x14046c180: s.clob(); s.ret(OBJ+0x20800); return True
        if a==0x14123741c:
            r='r%d'%len(s.rand); s.rand.append((r,'I',('i',0),('i',32768))); s.conc[r]=c=10000+SEED[1]; s.clob(); s.reg['rax']=('v',r); s.ret(c); return True
        if a in(0x1409d1b60,):
            k=s.iarg('edx')
            v=EMPOOL+0x358*(k[1]&0x7f) if k[0]=='i' else EMPOOL+0x358*127
            s.clob(); s.ret(v); return True
        if a==0x14081d310: s.clob(); s.ret(OBJ+0x100); return True
        if a==0x140394930: s.clob(); s.ret(OBJ+0x200); return True
        if a in(0x1403949d0,): s.clob(); s.ret(OBJ+0x400); return True
        if a==0x14081d020: s.clob(); s.ret(0); return True
        if a==0x14081d340: s.conc['tick']=100000; s.clob(); s.reg['rax']=('v','tick'); s.ret(100000); return True
        if a in(0x140d0f9c0,0x140d0fa30):
            x=s.iarg('ecx'); e=('pulse' if a==0x140d0f9c0 else 'spulse',x); s.fret(e,.5); return True
        if a in(0x1411fe180,0x140c39b70): s.clob(); s.ret(0); return True
        if a==0x14140e6e0:
            p=R('rcx'); n=0
            while uc.mem_read(p+n,1)[0]: n+=1
            s.clob(); s.ret(n); return True
        if a in(0x14140db20,0x14140d0d0):
            d,q,n=R('rcx'),R('rdx'),R('r8'); uc.mem_write(d,bytes(uc.mem_read(q,n)))
            t=[(k,s.mem.get(q+k)) for k in range(n) if q+k in s.mem]; s.setm(d,n,None)
            for k,v in t: s.mem[d+k]=v
            s.clob(); s.ret(d); return True
        if a in MATH:
            n=MATH[a]; x=s.xarg(0); y=(s.xarg(1),) if n in('fmod','atan2','pow') else ()
            e=mk(n,x,*y); s.fret(e,ev(e,s.conc)); return True
        if a in NATIVE or a in s.native or native(a): return False
        s.warn('CALL %x %s @%x'%(a,names.get(a,'')[:60],s.ip)); s.partial=True
        s.xmm[0]=[None]*4; s.clob(); s.ret(0); uc.reg_write(UX[0],0); return True
    def callback(s,f,k):
        # std::function: the implementation pointer is at +0x38, _Do_call is virtual 2
        uc=s.uc; q=lambda x:int.from_bytes(uc.mem_read(x,8),'little')
        if not f or not q(f+0x38): return False
        im=q(f+0x38); t=q(q(im)+0x10); s.native=set(s.native)|{t}
        s.clob(); uc.reg_write(UR['rcx'],im); uc.reg_write(UR['rdx'],EMPOOL+0x358*k+0x88); uc.reg_write(UC_X86_REG_RIP,t); return True
    V3=0; BC=0; native=set()
    def code(s,uc,addr,size,ud):
        s.n+=1
        if s.n>400000: s.stop='long'; uc.emu_stop(); return
        s.ip=addr
        if addr==STUB: uc.emu_stop(); return
        if addr>=STUB and addr<STUB+0x10000:
            if s.call(addr): return
        try: 
            if s.entry and addr!=s.start and (addr in ALLFN or addr in s.fnset):
                if s.call(addr): return
            if addr==0x14097da2c:
                # kind 0x286 adds a table entry {-7, 0, 7} chosen by the angle 0, 1 or 2
                e=mk('fadd',s.xmm[0][0],mk('fmul',mk('isub',mk('f2i',('v','angle')),('i',1)),('f',7.0)))
                s.xmm[0][0]=e; c=struct.pack('<f',ev(e,s.conc)); uc.reg_write(UX[0],int.from_bytes(c,'little')); uc.reg_write(UC_X86_REG_RIP,addr+5); return
            i=s.cache.get(addr)
            if i is None:
                i=next(md.disasm(bytes(uc.mem_read(addr,15)),addr)); s.cache[addr]=i
            s.step(i)
        except Fail as e: s.warn('FAIL %s'%e); s.stop='fail'; uc.emu_stop()
        except Exception as e:
            import traceback; s.warn('EXC %x %r'%(addr,e)); s.tb=traceback.format_exc(); s.stop='exc'; uc.emu_stop()
    def step(s,i):
        m=i.mnemonic; o=i.operands; uc=s.uc
        if m in('nop','jmp','int3','cld','wait'):
            if m=='jmp' and o[0].type!=X.X86_OP_IMM: 
                e,_=s.opv(i,o[0])
                if e is not None: s.warn('JMP tainted %x'%i.address)
            elif m=="jmp" and abs(o[0].imm-i.address)>0x8000 and not (0x140862b80<=o[0].imm<0x14086a680 or 0x14086ac20<=o[0].imm<0x1409ced00): s.fnset.add(o[0].imm)
            return
        if m=='call':
            t=o[0]
            if t.type==X.X86_OP_IMM: s.fnset.add(t.imm)
            else: 
                _,c=s.opv(i,t); s.fnset.add(c)
            return
        if m=='ret': return
        if m=='push': 
            e=None
            if o[0].type==X.X86_OP_REG: e=s.rreg(i.reg_name(o[0].reg))
            s.setm(uc.reg_read(UC_X86_REG_RSP)-8,8,e); return
        if m=='pop': s.setreg(i.reg_name(o[0].reg),s.getm(uc.reg_read(UC_X86_REG_RSP),8)); return
        if m in('rep movsb','rep movsq','rep movsd'):
            n=uc.reg_read(UC_X86_REG_RCX)*{'b':1,'q':8,'d':4}[m[-1]]; a=uc.reg_read(UC_X86_REG_RSI); d=uc.reg_read(UC_X86_REG_RDI)
            t=[(k,s.mem.get(a+k)) for k in range(n) if a+k in s.mem]; s.setm(d,n,None)
            for k,v in t: s.mem[d+k]=v
            return
        if m=='rep stosb': s.setm(uc.reg_read(UC_X86_REG_RDI),uc.reg_read(UC_X86_REG_RCX),None); return
        if m[0]=='j':
            cc=m[1:]
            c=s.flagcond(cc) if s.flags else None
            # Go there ourselves: flags written here do not always reach the emulated jump.
            if c is not None: uc.reg_write(UC_X86_REG_RIP,o[0].imm if (s.branch(c) if c[0]!='cb' else c[1]) else i.address+i.size)
            return
        if m.startswith('set') or m.startswith('cmov'):
            cc=m[3:] if m[0]=='s' else m[4:]
            c=s.flagcond(cc) if s.flags else None
            if c is None:
                v=cond(cc,uc.reg_read(UC_X86_REG_EFLAGS))
                if m[0]=='s': s.dst(i,o[0],None)
                elif v: s.dst(i,o[0],s.opv(i,o[1])[0])
                return
            v=s.branch(c) if c[0]!='cb' else c[1]
            if m[0]=='s':
                s.dst(i,o[0],None)
                if o[0].type==X.X86_OP_REG: uc.reg_write(UR[i.reg_name(o[0].reg)],int(v))
                else: uc.mem_write(s.ea(i,o[0]),bytes([int(v)]))
            else:
                n=i.reg_name(o[0].reg); e,x=s.opv(i,o[1] if v else o[0])
                if v: s.dst(i,o[0],e)
                uc.reg_write(UR[R64[n]] if o[0].size>=4 else UR[n],x)
            uc.reg_write(UC_X86_REG_RIP,i.address+i.size); return
        if m in('mov','movzx','movsx','movsxd','movabs','movd','movq','movss','movsd','cvtss2sd','cvtsd2ss','xchg','cvtps2pd','cvtpd2ps','cvtdq2pd'):
            if m=='xchg':
                if o[0].type==o[1].type==X.X86_OP_REG:
                    a,b=i.reg_name(o[0].reg),i.reg_name(o[1].reg); x,y=s.rreg(a),s.rreg(b); s.setreg(a,y); s.setreg(b,x)
                return
            if m=='mov' and o[1].type==X.X86_OP_MEM and o[1].size==8:
                a=s.ea(i,o[1]); lo,hi=s.getm(a,4),s.getm(a+4,4)
                e=s.getm(a,8)
                if e is None and (lo is not None or hi is not None):
                    e=('pair',lo if lo is not None else I(int.from_bytes(uc.mem_read(a,4),'little')),hi if hi is not None else I(int.from_bytes(uc.mem_read(a+4,4),'little')))
                s.dst(i,o[0],e); return
            e,_=s.opv(i,o[1])
            if o[0].type==X.X86_OP_MEM and e is not None and e[0]=='pair':
                a=s.ea(i,o[0]); s.setm(a,8,None)
                for k in(0,1):
                    if fv(e[1+k]): s.setm(a+4*k,4,e[1+k])
                return
            if e is not None and e[0]=='pair' and o[0].size==4: e=e[1] if fv(e[1]) else None
            if o[0].type==X.X86_OP_REG and o[1].type==X.X86_OP_REG and m in('movss','movsd'):
                k=int(i.reg_name(o[0].reg)[3:]); s.xmm[k]=[e]+s.xmm[k][1:]; return
            s.dst(i,o[0],e); return
        if m in('movaps','movups','movdqu','movdqa','movapd','movupd','lddqu'):
            if o[1].type==X.X86_OP_REG: l=list(s.xmm[int(i.reg_name(o[1].reg)[3:])])
            else:
                a=s.ea(i,o[1]); l=[s.getm(a+4*k,4) for k in range(4)]
            if o[0].type==X.X86_OP_REG: s.xmm[int(i.reg_name(o[0].reg)[3:])]=l
            else:
                a=s.ea(i,o[0]); s.setm(a,16,None)
                for k in range(4):
                    if l[k] is not None: s.setm(a+4*k,4,l[k])
            return
        if m=='lea':
            e=[]
            mm=o[1].mem
            for r in(mm.base,mm.index):
                if r and i.reg_name(r)!='rip' and s.rreg(i.reg_name(r)) is not None: e.append(r)
            if e:
                x=('i',mm.disp)
                for r,sc in((mm.base,1),(mm.index,mm.scale)):
                    if r:
                        n=i.reg_name(r); y=s.rreg(n); y=y if y is not None else ('i',uc.reg_read(UR[n]))
                        x=mk('iadd',x,mk('imul',y,('i',sc)))
                s.setreg(i.reg_name(o[0].reg),x)
            else: s.setreg(i.reg_name(o[0].reg),None)
            return
        if m in('addss','subss','mulss','divss','minss','maxss','addsd','subsd','mulsd','divsd','minsd','maxsd','addps','subps','mulps'):
            sz=4 if m[-1]=='s' and m[-2]=='s' else 8
            if m.endswith('ps'): 
                if any(s.xmm[int(i.reg_name(o[0].reg)[3:])]): s.warn('ps op'); 
                s.dst(i,o[0],None); return
            a,ac=s.opv(i,o[0],sz); b,bc=s.opv(i,o[1],sz)
            if a is None and b is None: return
            C=(lambda c:F(c)) if sz==4 else (lambda c:('f',struct.unpack('<d',struct.pack('<Q',c&(2**64-1)))[0]))
            k=int(i.reg_name(o[0].reg)[3:])
            s.xmm[k][0]=mk('f'+m[:3],a if a is not None else C(ac),b if b is not None else C(bc))
            if not fv(s.xmm[k][0]): s.xmm[k][0]=None
            return
        if m in('cvtsi2ss','cvtsi2sd','cvtdq2ps','cvttss2si','cvttsd2si','sqrtss','cvtss2si','sqrtpd','sqrtsd','sqrtps'):
            e,_=s.opv(i,o[1],4 if o[1].size>8 else None)
            if e is not None: e=mk({'cvtsi2ss':'i2f','cvtsi2sd':'i2f','cvtdq2ps':'i2f','sqrtss':'sqrt','sqrtpd':'sqrt','sqrtsd':'sqrt','sqrtps':'sqrt'}.get(m,'f2i'),e)
            s.dst(i,o[0],e); return
        if m in('xorps','pxor','xorpd'):
            if o[0].type==o[1].type and o[0].reg==o[1].reg: s.dst(i,o[0],None); return
            e,_=s.opv(i,o[0],4); b,bc=s.opv(i,o[1],4)
            if e is not None: s.dst(i,o[0],mk('fsub',('f',0.0),e)); 
            return
        if m in('andps','andpd'):
            e,_=s.opv(i,o[0],4)
            if e is not None: s.dst(i,o[0],mk('abs',e))
            return
        if m in('unpcklps','unpcklpd','shufps','movlhps'):
            a=s.xmm[int(i.reg_name(o[0].reg)[3:])]; b=s.xmm[int(i.reg_name(o[1].reg)[3:])] if o[1].type==X.X86_OP_REG else [None]*4
            if m=='unpcklps': r=[a[0],b[0],a[1],b[1]]
            elif m=='shufps': im=o[2].imm; r=[a[im&3],a[im>>2&3],b[im>>4&3],b[im>>6&3]]
            else: r=[a[0],a[1],b[0],b[1]]
            s.xmm[int(i.reg_name(o[0].reg)[3:])]=r; return
        if m in('comiss','ucomiss','comisd','ucomisd'):
            sz=4 if m[-2]=='s' and m.endswith('ss') else 8
            a,ac=s.opv(i,o[0],sz); b,bc=s.opv(i,o[1],sz)
            C=(lambda c:F(c)) if sz==4 else (lambda c:('f',struct.unpack('<d',struct.pack('<Q',c&(2**64-1)))[0]))
            s.flags=None if a is None and b is None else('fcmp',a if a is not None else C(ac),b if b is not None else C(bc)); return
        if m in('cmp','test'):
            a,ac=s.opv(i,o[0]); b,bc=s.opv(i,o[1])
            if a is None and b is None: s.flags=None; return
            sz=o[0].size
            f=lambda c:('i',c-(1<<8*sz) if c>>(8*sz-1)&1 else c)
            if m=='cmp': s.flags=('icmp',a if a is not None else f(ac),b if b is not None else f(bc))
            elif o[0].type==o[1].type==X.X86_OP_REG and o[0].reg==o[1].reg: s.flags=('icmp',a,('i',0))
            else: s.flags=('icmp',mk('iand',a if a is not None else f(ac),b if b is not None else f(bc)),('i',0))
            return
        if m in('cdqe','cdq','cwde','cqo'):
            if m=='cdq':
                e=s.reg.get('rax'); s.setreg('rdx',mk('sgn',e) if e is not None else None)
            return
        if m in('inc','dec','neg','not'):
            e,_=s.opv(i,o[0])
            if e is not None:
                e=mk('isub',('i',0),e) if m=='neg' else mk('iadd',e,('i',1 if m=='inc' else -1)); s.dst(i,o[0],e); s.flags=('icmp',e,('i',0))
            else: s.flags=None
            return
        if m=='imul' and len(o)==1:
            a=s.reg.get('rax'); b,bc=s.opv(i,o[0]); s.reg.pop('rax',None); s.reg.pop('rdx',None); s.flags=None
            if a is None and b is None: return
            a=a if a is not None else I(uc.reg_read(UC_X86_REG_EAX)); b=b if b is not None else I(bc)
            s.reg['rax']=mk('imul',a,b); s.reg['rdx']=mk('high',a,b); return
        if m in('add','sub','imul','and','or','xor','shl','sar','shr'):
            if m=='xor' and o[0].type==o[1].type==X.X86_OP_REG and o[0].reg==o[1].reg: s.dst(i,o[0],None); s.flags=None; return
            d=o[0]; a,ac=s.opv(i,o[-2] if len(o)==3 else o[0]); b,bc=s.opv(i,o[-1])
            if a is None and b is None: 
                s.flags=None
                if len(o)==3: s.dst(i,d,None)
                return
            sz=d.size; f=lambda c,z=sz:('i',c-(1<<8*z) if c>>(8*z-1)&1 else c)
            e=mk('i'+m,a if a is not None else f(ac),b if b is not None else f(bc,o[-1].size if o[-1].type!=X.X86_OP_IMM else sz)); s.dst(i,d,e if fv(e) else None); s.flags=('icmp',e,('i',0)); return
        if m in('idiv','div'):
            a=s.reg.get('rax'); b,bc=s.opv(i,o[0])
            if a is None and b is None: s.reg.pop('rax',None); s.reg.pop('rdx',None); return
            a=a if a is not None else I(uc.reg_read(UC_X86_REG_EAX)); b=b if b is not None else I(bc)
            s.reg['rax']=mk('idiv',a,b); s.reg['rdx']=mk('irem',a,b); return
        if m=='sbb' and o[0].type==o[1].type==X.X86_OP_REG and o[0].reg==o[1].reg:
            c=s.flagcond('b') if s.flags else None
            s.dst(i,o[0],None); s.flags=None
            if c is not None and c[0]!='cb':
                n=i.reg_name(o[0].reg); uc.reg_write(UR[R64[n]] if o[0].size>=4 else UR[n],((1<<8*o[0].size)-1) if s.branch(c) else 0); uc.reg_write(UC_X86_REG_RIP,i.address+i.size)
            return
        if m.startswith('lock') or m in('xadd','movntps','ldmxcsr','stmxcsr','xgetbv','cpuid','bt','sbb','adc'):
            t=[s.opv(i,x)[0] for x in o]
            if any(t): s.warn('op %s %x'%(m,i.address))
            for x in o[:1]: s.dst(i,x,None)
            s.flags=None; return
        t=[s.opv(i,x)[0] if x.size<=8 or x.type==X.X86_OP_REG else None for x in o]
        if any(x is not None for x in t): s.warn('UNK %s %s %x'%(m,i.op_str,i.address)); s.partial=True
        if o and o[0].type==X.X86_OP_REG and i.reg_name(o[0].reg) in R64: s.setreg(i.reg_name(o[0].reg),None)
        s.flags=None
    # ---- run
    def go(s,fn,rcx,rdx=0,r8=0,r9=0,stack=(),xmm3=None,rege=None):
        uc=s.uc; sp=STK+0xf0000
        uc.mem_write(sp-0x100,b'\0'*0x200)
        uc.mem_write(sp,struct.pack('<Q',STUB))
        for k,v in enumerate(stack): uc.mem_write(sp+0x28+8*k,struct.pack('<Q',v))
        for r,v in((UC_X86_REG_RCX,rcx),(UC_X86_REG_RDX,rdx),(UC_X86_REG_R8,r8),(UC_X86_REG_R9,r9),(UC_X86_REG_RSP,sp)): uc.reg_write(r,v)
        s.reg=dict(rege or {}); s.xmm=[[None]*4 for _ in range(16)]; s.flags=None
        for k in range(16): uc.reg_write(UX[k],0)
        if xmm3: uc.reg_write(UX[3],f2b(xmm3[1])); s.xmm[3]=[xmm3[0],None,None,None]
        s.start=fn; s.entry=True; s.fnset=set()
        try: uc.emu_start(fn,STUB,count=0)
        except UcError as e: s.warn('UC %s at %x'%(e,uc.reg_read(UC_X86_REG_RIP))); s.stop=s.stop or 'uc'
    def one(s,prefix,stage='both'):
        uc=s.uc
        s.prefix=prefix; s.taken=[]; s.path=[]; s.known={}; s.dom={}; s.bind={}; s.rand=[]; s.mem={}; s.warns=[]; s.partial=False
        s.surfs={}; s.tex=None; s.curves=[]; s.adds=[]; s.brk=HEAP; s.n=0; s.stop=None; s.conc={}
        uc.mem_write(OBJ,b'\0'*0x200000)
        uc.mem_write(s.tls+0x58,struct.pack('<Q',s.tls+0x100)); uc.mem_write(s.tls+0x100,struct.pack('<Q',s.tls+0x1000)*64); uc.mem_write(s.tls+0x1000,struct.pack('<i',-2**31)*0x400)
        uc.mem_write(SURF+0x8000,b''.join(struct.pack('<Q',STUB+k) for k in range(0,0x400,8)))
        uc.mem_write(EM+0x348,struct.pack('<Q',PS)); uc.mem_write(PS+0x90,struct.pack('<Q',POOL)); uc.mem_write(PS+0x98,struct.pack('<Q',EMPOOL))
        def sym(a,n,c,sz=4):
            if isinstance(c,float): c=c*(1+SEED[1]*.37)+SEED[1]
            (s.conc.__setitem__(n,c),uc.mem_write(a,struct.pack('<f',c) if isinstance(c,float) else struct.pack('<I',c&0xffffffff)[:sz]),s.mem.__setitem__(a,(('v',n),sz)))
        P=OBJ+0x800
        uc.mem_write(P,struct.pack('<ff',1000.5,700.25))
        s.conc['angle']=37.0
        s.go(0x140862b80,EM,s.kind,P,0,stack=(0,),xmm3=(('v','angle'),37.0))
        if s.stop: return None
        rd=lambda a,f:struct.unpack('<'+f,uc.mem_read(a,struct.calcsize(f)))[0]
        s.vars={}
        for o,n,f in VARS:
            e=s.mem.get(EM+o); v=rd(EM+o,f); s.vars[n]=e[0] if e else v
        s.initrand=len(s.rand); s.initpath=len(s.path)
        # symbolic inputs for the settings
        for a,n,c in((0x88,'px',1000.5),(0x8c,'py',700.25),(0x90,'ox',3.5),(0x94,'oy',-2.25),(0x98,'angle',37.0),(0xc8,'tr',.9),(0xcc,'tg',.8),(0xd0,'tb',.7),(0xd8,'tx',1100.0),(0xdc,'ty',620.0),(0xe0,'sx',1.25),(0xe4,'sy',1.5)): sym(EM+a,n,c)
        for a,n,c in((0xe8,'variant',1),(0xec,'spx',1.5),(0xf0,'spy',2.5),(0x108,'fx',2),(0x10c,'fy',3),(0x110,'bm',1),(0x120,'count',1),(0x114,'net',7)): sym(EM+a,n,c)
        sym(EM+0x118,'elapsed',.5); sym(EM+0xac,'life',.5); sym(EM+0xa0,'num',3); sym(EM+0xb8,'every',.3)
        sym(EM+0x104,'toggle',1,1); s.dom['toggle']=[0,1]
        sym(EM+0x11c,'left',0,1); s.dom['left']=[0,1]
        uc.mem_write(PT+0xd8,struct.pack('<Q',FR)); 
        s.go(0x1409d55b0,PT)
        # what EmitParticle sets
        w=lambda a,b:uc.mem_write(PT+a,b)
        w(0xd8,struct.pack('<Q',FR)); w(0x290,struct.pack('<I',s.kind)); w(0x278,struct.pack('<Q',EM)); 
        s.setm(PT+0x1bc,4,mk('fadd',('v','px'),('v','ox'))); s.setm(PT+0x1c0,4,mk('fadd',('v','py'),('v','oy')))
        w(0x1bc,struct.pack('<ff',1004.0,698.0)); 
        for k,n in enumerate(('tr','tg','tb')): s.setm(PT+0x158+4*k,4,('v',n)); w(0x158+4*k,struct.pack('<f',s.conc[n]))
        s.base=bytes(uc.mem_read(PT,0x320)); s.basemem={k-PT:v for k,v in s.mem.items() if PT<=k<PT+0x320}
        s.ebase=bytes(uc.mem_read(EM,0x358)); s.ebmem={k-EM:v for k,v in s.mem.items() if EM<=k<EM+0x358}
        s.conc['i']=0; s.conc['slot']=3
        per=s.vars['per']; per=per if isinstance(per,int) else 1
        # Whoever starts an emitter of one particle may ask for more (the wings of 6144 do).
        if per<=1: per=16
        s.dom['i']=list(range(per)) if per<=64 else None
        if s.dom['i']==[0]: s.bind['i']=0
        for fn in PARTS:
            sp=STK+0xf0000
            s.mem={k:v for k,v in s.mem.items() if not STK<=k<STK+0x100000}
            s.mem[sp+0x28]=(('v','slot'),4)
            s.go(fn,EM,PS,PT,0,stack=(3,),rege={'r9':('v','i')} if per>1 else {})
            if s.stop: return None
        return True
def cond(cc,f):
    CF,PF,ZF,SF,OF=f&1,f>>2&1,f>>6&1,f>>7&1,f>>11&1
    return {'e':ZF,'ne':1-ZF,'a':not CF and not ZF,'ae':not CF,'b':CF,'be':CF or ZF,'g':not ZF and SF==OF,'ge':SF==OF,'l':SF!=OF,'le':ZF or SF!=OF,'s':SF,'ns':1-SF,'p':PF,'np':1-PF}[cc]
import functools
class E(tuple):
    def __hash__(s):
        h=s.__dict__.get('h')
        if h is None: h=s.__dict__['h']=tuple.__hash__(s)
        return h
    def __reduce__(s): return (E,(tuple(s),))
POOLX={}
def intern(e):
    return POOLX.setdefault(e,e)
@functools.lru_cache(None)
def fv(e):
    if e[0]=='v': return frozenset([e[1]])
    if e[0] in('f','i','cb'): return frozenset()
    # These follow the clock: both sides of a branch on them happen.
    r=frozenset(['clock']) if e[0] in('pulse','spulse','rainbow') else frozenset()
    for x in e[1:]: r|=fv(x)
    return r
def nonneg(e):
    if e[0]=='fadd': return nonneg(e[1]) and nonneg(e[2])
    if e[0]=='fmul': return e[1]==e[2] or nonneg(e[1]) and nonneg(e[2])
    return e[0] in('sqrt','abs') or e[0]=='f' and e[1]>=0
def cdiv(a,b):
    q=abs(a)//abs(b); return q if (a<0)==(b<0) else -q
OPS={'fadd':lambda a,b:a+b,'fsub':lambda a,b:a-b,'fmul':lambda a,b:a*b,'fdiv':lambda a,b:a/b if b else 0.0,'fmin':min,'fmax':max,'iadd':lambda a,b:a+b,'isub':lambda a,b:a-b,'iimul':lambda a,b:a*b,'imul':lambda a,b:a*b,'iand':lambda a,b:a&b,'ior':lambda a,b:a|b,'ixor':lambda a,b:a^b,'ishl':lambda a,b:a<<b,'isar':lambda a,b:a>>b,'ishr':lambda a,b:(a&0xffffffff)>>b,'high':lambda a,b:(a*b)>>32,'idiv':cdiv,'irem':lambda a,b:a-b*cdiv(a,b),
'i2f':float,'f2i':int,'sin':math.sin,'cos':math.cos,'sqrt':lambda a:math.sqrt(max(a,0)),'abs':abs,'atan2':math.atan2,'acos':lambda a:math.acos(max(-1,min(1,a))),'floor':lambda a:float(math.floor(a)),'tan':math.tan,'fmod':lambda a,b:math.fmod(a,b) if b else 0.0,'sgn':lambda a:-1 if a<0 else 0,'>':lambda a,b:a>b,'<':lambda a,b:a<b,'>=':lambda a,b:a>=b,'<=':lambda a,b:a<=b,'==':lambda a,b:a==b,'!=':lambda a,b:a!=b,'pulse':lambda a:.5,'paint':lambda a:0x44332211,'rainbow':lambda a:0x44332211,'spulse':lambda a:.5}
U=lambda a:int(a)&0xffffffff
for _c in('>','<','>=','<='): OPS['u'+_c]=(lambda g:lambda a,b:g(U(a),U(b)))(OPS[_c])
def ev(e,env,memo=None):
    if e[0]=='v': return env[e[1]]
    if e[0] in('f','i','cb'): return e[1]
    if memo is None: memo={}
    k=id(e)
    if k in memo: return memo[k]
    r=memo[k]=OPS[e[0]](*[ev(x,env,memo) for x in e[1:]]); return r
FL={'atan2','acos','floor','tan','fmod','fadd','fsub','fmul','fdiv','fmin','fmax','i2f','sin','cos','sqrt','abs'}
def r32(x): return b2f(f2b(x)) if abs(x)<3e38 else x
def mk(op,*a):
    if op=='iimul': op='imul'
    if op not in('pulse','spulse','rainbow') and all(not fv(x) for x in a):
        v=ev((op,)+a,{}); return ('f',r32(v)) if op in FL else ('i',int(v))
    if op in('fadd','iadd') and a[1][1:]==(0,) or op in('fadd',) and a[1]==('f',0.0): return a[0]
    if op in('fadd','iadd') and a[0][0] in 'fi' and a[0][1]==0: return a[1]
    if op in('fsub','isub') and a[1][0] in 'fi' and a[1][1]==0: return a[0]
    if op in('fmul','imul') and a[1][0] in 'fi' and a[1][1]==1: return a[0]
    if op in('fmul','imul') and a[0][0] in 'fi' and a[0][1]==1: return a[1]
    if op=='fdiv' and a[1]==('f',1.0): return a[0]
    if op in('fmul',) and (a[0]==('f',0.0) or a[1]==('f',0.0)): return ('f',0.0)
    return intern(E((op,)+a))
def num(x):
    return repr(int(x)) if x==int(x) and abs(x)<1e7 else '%.7g'%x
def show(e):
    if not isinstance(e,tuple): return num(e) if isinstance(e,(int,float)) else str(e)
    if e[0]=='v': return e[1]
    if e[0]=='f': return num(e[1])
    if e[0]=='i': return str(e[1])
    if e[0]=='cb': return str(e[1])
    s={'fadd':'+','fsub':'-','fmul':'*','fdiv':'/','iadd':'+','isub':'-','imul':'*','iand':'&','irem':'%','idiv':'//'}
    if e[0] in s: return '(%s%s%s)'%(show(e[1]),s[e[0]],show(e[2]))
    if e[0] in('<','>','<=','>=','==','!=','u<','u>','u<=','u>='): return '%s%s%s'%(show(e[1]),e[0],show(e[2]))
    return e[0]+'('+','.join(show(x) for x in e[1:])+')'
VARS=[(0x90,'ox','f'),(0x94,'oy','f'),(0x98,'angle','f'),(0x9c,'prio','i'),(0xa0,'num','i'),(0xa4,'max','i'),(0xa8,'inf','B'),(0xac,'life','f'),(0xb0,'inflife','B'),(0xb4,'timer','f'),(0xb8,'every','f'),(0xbc,'min','f'),(0xc0,'maxi','f'),(0xc4,'rnd','B'),(0xc8,'tr','f'),(0xcc,'tg','f'),(0xd0,'tb','f'),(0xd4,'per','i'),(0xd8,'tx','f'),(0xdc,'ty','f'),(0xe0,'sx','f'),(0xe4,'sy','f'),(0xe8,'variant','i'),(0xec,'v_ec','i'),(0xf0,'v_f0','i'),(0xf8,'check','B'),(0xf9,'speedup','B'),(0xfc,'speedv','f'),(0x100,'delay','f'),(0x104,'toggle','B'),(0x105,'v105','B'),(0x108,'v108','i'),(0x10c,'v10c','i'),(0x110,'v110','i'),(0x114,'net','i'),(0x118,'elapsed','f'),(0x11c,'left','B')]
ALLFN=set()
SEED=[.4,0]
MATH={0x141239930:'atan2',0x141211d60:'acos',0x141211400:'floor',0x14125d120:'tan',0x1412459e0:'fmod'}
def native(a):
    if 0x14085ef00<=a<0x140862070 or 0x140862b00<=a<0x140862b80: return True
    if 0x1409ce0b0<=a<0x1409ce0a0+0x160: return True
    if 0x1409ced00<=a<0x1409cf270 or 0x1409d5000<=a<0x1409d55b0: return True
    if 0x1403a4000<=a<0x1403a8600: return True
    n=names.get(a,'')
    if n.startswith(('CL_Vec2<','CL_Angle::','LerpFloat','AngleBetweenPoints','GetSign','UnwindAngle','std::vector<','WrapAround','std::operator+<char','std::basic_string<')): return True
    return a in EXTRA
EXTRA={0x140044fd0,0x1406b3f50,0x1406ab890,0x140549620,0x14086a9b0,0x1403bb620,0x140862b70,0x140258f40,0x140258f50,0x140258f60,0x140048170,0x140048920,0x140041e90,0x140841640,0x1403a3b90}
NATIVE=set([0x140539760,0x1408629f0,0x1411fe630,0x14086a680,0x140046090,0x140046210,0x140045e70,0x140071360,0x140041e90,0x140045fe0,0x1409d55b0,0x1409d5060,0x1409d5080,0x140860e00,0x14054e2c0])
