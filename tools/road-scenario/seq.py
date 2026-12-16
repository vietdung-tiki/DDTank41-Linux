import json,sys
started=False
for l in open(sys.argv[1]):
    j=json.loads(l)
    if j['dir']=='inj': started=True
    if not started: continue
    h=j['hex'][40:]
    if j['code']==3:
        try: print(j['dir'],3,bytes.fromhex(h[12:]).decode('utf8','replace')[:70]); continue
        except: pass
    if j['code'] in (38,67): print(j['dir'],j['code'],j['len']); continue
    print(j['dir'], j['code'], j['len'], h[:80])
