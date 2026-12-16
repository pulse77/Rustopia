// Send this client's HTTP discovery to its own fixture. Loopback port 80 only.
'use strict';
Interceptor.attach(Process.getModuleByName('ws2_32.dll').getExportByName('connect'), {
    onEnter(a) {
        const s = a[1];
        if (s.readU16() === 2 && s.add(2).readU16() === 0x5000 && s.add(4).readU32() === 0x0100007f)
            s.add(2).writeU16(((HTTP & 255) << 8) | (HTTP >> 8));
    }
});
