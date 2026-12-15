import json,sys
def load(f):
    out=[]
    for l in open(f):
        j=json.loads(l)
        out.append(j)
    return out
def s2c(js): return [(j['code'],j['hex'][40:]) for j in js if j['dir']=='s2c' and j['code'] not in (10,)]
def dec178(h):
    b=bytes.fromhex(h); i=0
    n=int.from_bytes(b[0:4],'big',signed=True); i=4; qs=[]
    for _ in range(n):
        qid=int.from_bytes(b[i:i+4],'big'); comp=b[i+4]; c=[int.from_bytes(b[i+5+4*k:i+9+4*k],'big',signed=True) for k in range(4)]
        dt=b[i+21:i+28].hex(); rf=int.from_bytes(b[i+28:i+32],'big',signed=True); rd=int.from_bytes(b[i+32:i+36],'big',signed=True); ex=b[i+36]
        qs.append((qid,comp,c,dt,rf,rd,ex)); i+=37
    return qs, b[i:].hex()
a,b=load(sys.argv[1]),load(sys.argv[2])
A,B=s2c(a),s2c(b)
codes=lambda X:[c for c,_ in X]
import difflib
sm=difflib.SequenceMatcher(a=codes(A),b=codes(B),autojunk=False)
for op,i1,i2,j1,j2 in sm.get_opcodes():
    if op=='equal':
        for k in range(i2-i1):
            ca,ha=A[i1+k]; cb,hb=B[j1+k]
            if ha!=hb:
                if ca==178:
                    qa,sa=dec178(ha); qb,sb=dec178(hb)
                    print('178 #%d differs: n=%d/%d states_eq=%s'%(i1+k,len(qa),len(qb),sa==sb))
                    for x,y in zip(qa,qb):
                        if x!=y: print('   cs',x,'\n   rs',y)
                    if len(qa)!=len(qb): print('   ids cs',[q[0] for q in qa][:30],'\n   ids rs',[q[0] for q in qb][:30])
                else:
                    print('code %d #%d differs len %d/%d'%(ca,i1+k,len(ha),len(hb)), ha[:120], '|', hb[:120])
    else:
        print(op,'cs',codes(A)[i1:i2],'rs',codes(B)[j1:j2])
