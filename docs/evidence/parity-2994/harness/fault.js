'use strict';
const base = Process.mainModule.base;
const name = p => { const m = Process.findModuleByAddress(p); return m ? m.name + '+' + p.sub(m.base) : '' + p; };
Process.setExceptionHandler(d => {
  send({fault: d.type, at: name(d.address), mem: d.memory ? [d.memory.operation, '' + d.memory.address] : null,
        bt: Thread.backtrace(d.context, Backtracer.ACCURATE).slice(0, 14).map(name)});
  return false; });
for (const n of ['TerminateProcess', 'ExitProcess']) {
  const f = Module.findGlobalExportByName ? Module.findGlobalExportByName(n) : Module.findExportByName(null, n);
  if (f) Interceptor.attach(f, { onEnter() { send({exit: n, bt: Thread.backtrace(this.context, Backtracer.ACCURATE).slice(0, 14).map(name)}); } });
}
rpc.exports = { ping() { return 1; } };
