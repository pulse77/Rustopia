// Read-only probe (node): discovery, dashboard, OAuth redirect headers and the user-cancel callback. Never signs in. Argument: platformID (0 = Windows).
const crypto=require('crypto'),fs=require('fs');
const UA_UBI="UbiServices_SDK_2022.Release.9_PC64_ansi_static",UA="Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko)";
const md5=t=>crypto.createHash('md5').update(t).digest('hex').toUpperCase();
const jar=[];
const absorb=(h,r)=>{for(const c of r.headers.getSetCookie()){const [p,...a]=c.split(';');const i=p.indexOf('=');const n=p.slice(0,i).trim(),v=p.slice(i+1);let d=h;for(const x of a){const m=x.trim().match(/^domain=\.?(.+)$/i);if(m)d=m[1].toLowerCase()}const o=jar.find(q=>q.n==n&&q.d==d);if(o)o.v=v;else jar.push({n,v,d})}};
const ck=h=>jar.filter(c=>h==c.d||h.endsWith('.'+c.d)).map(c=>c.n+'='+c.v).join('; ');
async function go(m,u,ua,body,extra={},hops=8,stop){for(let i=0;i<hops;i++){const h=new URL(u).host;if(stop&&stop(h))return{stopped:u};
 const r=await fetch(u,{method:m,redirect:'manual',headers:{'User-Agent':ua,Accept:'*/*',...(ck(h)?{Cookie:ck(h)}:{}),...(body!=null&&m=='POST'?{'Content-Type':'application/x-www-form-urlencoded'}:{}),...extra},body:m=='POST'?body:undefined});
 absorb(h,r);const l=r.headers.get('location');console.log(' ',m,u.replace(/\?.*/,q=>'?'+[...new URLSearchParams(q)].map(([k,v])=>k+'='+(k=='valKey'?v:'<'+v.length+'>')).join('&')),'->',r.status,l?'Location: '+new URL(l,u).origin+new URL(l,u).pathname:'');
 if(r.status>=300&&r.status<400&&l){u=new URL(l,u).href;if(r.status<307){m='GET';body=null}continue}
 return{url:u,status:r.status,text:await r.text(),hdr:r.headers}}throw Error('hops')}
(async()=>{
 const V='5.62',P='228';const hs=t=>{let h=0x55555555;for(const b of [...Buffer.from(t),0])h=(((h<<5|h>>>27)>>>0)+b)>>>0;return h|0};
 const d=await go('POST','https://www.growtopia1.com/growtopia/server_data.php',UA_UBI,`platform=0&protocol=${P}&version=${V}`);
 const kv=Object.fromEntries(d.text.split('\n').map(l=>l.trim().split('|')).filter(x=>x.length>1));console.log('discovery keys',Object.keys(kv).join(','),'loginurl',kv.loginurl);
 const rid='0'.repeat(16)+crypto.randomBytes(8).toString('hex').toUpperCase(),hash=hs('RT');
 const K=["832aac071ffbcfc15bfe1d0a7ad15221","709296ddd04fc4074a7b443ecc0799aa","623de1e8fff22a2b3e0d7e01593e7c22","bb835e5a57e6c88e2449499ca487ced2","ea76e4d6009282186063fe9465f2d9ab"];
 const klv=md5(md5(md5(V))+K[0]+md5(md5(md5(P)))+K[1]+K[2]+md5(md5(rid))+K[3]+md5(md5(String(hash)))+K[4]);
 const body=`tankIDName|\ntankIDPass|\nrequestedName|\nf|1\nprotocol|${P}\ngame_version|${V}\ncbits|0\nplayer_age|22\nGDPR|1\nFCMToken|\ncategory|_-5100\ntotalPlaytime|0\nklv|${klv}\nmeta|${kv.meta}\nfhash|-716928004\nrid|${rid}\nplatformID|${process.argv[2]||0}\ndeviceVersion|0\ncountry|us\nhash|${hash}\nmac|02:00:00:00:00:00\nwk|NONE0\n`;
 const dash=await go('POST',`https://${kv.loginurl}/player/login/dashboard?valKey=40db4045f2d8c572efe8c4a060605726`,UA,body);
 console.log('dashboard',dash.status,dash.text.length);
 for(const w of ['google','apple']){const m=dash.text.match(new RegExp('href="(https://[^"]+/'+w+'/redirect[^"]*)"'));if(!m){console.log(w,'no link');continue}
 const u=m[1].replace(/&amp;/g,'&');const r=await fetch(u,{redirect:'manual',headers:{'User-Agent':UA,Cookie:ck('login.growtopiagame.com')}});absorb('login.growtopiagame.com',r);
 const l=r.headers.get('location');console.log(w,'redirect status',r.status,'set-cookie names',r.headers.getSetCookie().map(c=>c.split('=')[0]+' ['+c.split(';').slice(1).map(x=>x.trim()).filter(x=>!/expires|max-age/i.test(x)).join(',')+']').join(' '));
 if(l&&w=='google'){const st=new URL(l).searchParams.get('state');const c=await go('GET','https://login.growtopiagame.com/google/callback?error=access_denied&state='+encodeURIComponent(st),UA,null);console.log('CANCEL RESULT',c.status,c.hdr.get('content-type'),c.url.split('?')[0].replace(/eyJ[A-Za-z0-9%=_+-]{20,}/g,'<enc>'),'|',c.text.replace(/"token":"[^"]{8,}"/,'"token":"<r>"').slice(0,400))}if(l){const q=new URL(l);console.log('  ->',q.origin+q.pathname);for(const[k,v]of q.searchParams)console.log('    ',k,'=',/state|nonce|challenge$/.test(k)?'<'+v.length+' chars>':v)}else console.log((await r.text()).slice(0,1500))}
 const t=[...dash.text.matchAll(/token=([^"&]+)/g)].map(x=>decodeURIComponent(x[1]));console.log('link tokens same?',new Set(t).size==1,'len',t[0]&&t[0].length);
 try{const d=Buffer.from(t[0],'base64').toString('latin1');console.log('decoded shape:',d.replace(/[^\x20-\x7e\n]/g,'.').replace(/\|[^\n]*/g,'|<v>').slice(0,700))}catch(e){}
})()
