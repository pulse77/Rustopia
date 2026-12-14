// Only the 2.994 save-directory helper, immediately after SHGetFolderPathA.
// 14009fc30 builds its local char[272] at rbp-0x60. 14009fc50 tests HRESULT.
rpc.exports = {
    install() {
        const game = Process.mainModule;
        if (game.name.toLowerCase() !== 'growtopia.debuggable.exe' ||
            profile.length > 180) return false;
        const next = game.base.add(0x9fc4b);
        if (next.readU8() !== 0xbe || next.add(1).readU32() !== 15)
            throw Error('Unrecognized profile helper');
        Interceptor.attach(next, function () {
            this.context.rbp.sub(0x60).writeAnsiString(profile);
            this.context.rax = ptr(0);
        });
        Interceptor.flush();
        return true;
    }
};
