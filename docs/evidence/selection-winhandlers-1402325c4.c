
void FUN_1402325c4(void)

{
  ulonglong uVar1;
  int iVar2;
  undefined4 uVar3;
  uint uVar4;
  undefined8 uVar5;
  undefined8 *_Buf1;
  undefined8 *_Buf2;
  ulonglong _Size;
  undefined1 local_28 [16];
  undefined8 local_18;
  undefined8 local_10;

  uVar1 = DAT_1403feba0;
  if ((DAT_14040b6a1 == '\0') && (DAT_1403feba0 != 0)) {
    _Buf2 = &DAT_1403feb70;
    if (0xf < DAT_1403feb88) {
      _Buf2 = DAT_1403feb70;
    }
    _Buf1 = &DAT_1403feb90;
    if (0xf < DAT_1403feba8) {
      _Buf1 = DAT_1403feb90;
    }
    _Size = DAT_1403feb80;
    if (DAT_1403feba0 < DAT_1403feb80) {
      _Size = DAT_1403feba0;
    }
    if ((((_Size != 0) && (iVar2 = memcmp(_Buf1,_Buf2,_Size), iVar2 != 0)) ||
        (uVar1 < DAT_1403feb80)) || (DAT_1403feb80 < uVar1)) {
      uVar5 = FUN_1400a2050();
      uVar3 = FUN_1400077e8(uVar5);
      uVar4 = FUN_140008a88(uVar3);
      if (DAT_14040b6b0 <= uVar4) {
        local_18 = 0;
        local_10 = 0xf;
        local_28[0] = 0;
        FUN_140004d38(local_28,&DAT_1403feb90,0,0xffffffffffffffff);
        FUN_1402326a0(local_28);
      }
    }
  }
  return;
}
