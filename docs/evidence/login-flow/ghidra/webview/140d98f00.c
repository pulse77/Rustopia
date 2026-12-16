
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_140d98f00(void)

{
  longlong *plVar1;
  undefined1 auStack_98 [32];
  undefined8 uStack_78;
  undefined8 *puStack_60;
  undefined8 uStack_58;
  undefined8 uStack_50;
  ulonglong uStack_48;
  undefined1 auStack_40 [8];
  undefined1 auStack_38 [32];
  char cStack_18;
  ulonglong uStack_10;
  
  plVar1 = _DAT_1423ff9f0;
  uStack_10 = DAT_142221bc0 ^ (ulonglong)auStack_98;
  puStack_60 = (undefined8 *)0x0;
  uStack_58 = 0;
  uStack_50 = 0;
  uStack_48 = 0;
  puStack_60 = (undefined8 *)FUN_140607280(0x60);
  uStack_50 = 0x5f;
  uStack_48 = 0x5f;
  *puStack_60 = 0x73656e7520726176;
  puStack_60[1] = 0x6a624f6465706163;
  puStack_60[2] = 0x534a203d20746365;
  puStack_60[3] = 0x65737261702e4e4f;
  puStack_60[4] = 0x6e656d75636f6428;
  puStack_60[5] = 0x692e79646f622e74;
  *(undefined4 *)(puStack_60 + 6) = 0x72656e6e;
  *(undefined4 *)((longlong)puStack_60 + 0x34) = 0x4c4d5448;
  *(undefined4 *)(puStack_60 + 7) = 0x77203b29;
  *(undefined4 *)((longlong)puStack_60 + 0x3c) = 0x6f646e69;
  puStack_60[8] = 0x6f63656761702e77;
  puStack_60[9] = 0x6e7528746e65746e;
  puStack_60[10] = 0x4f64657061637365;
  *(undefined4 *)(puStack_60 + 0xb) = 0x63656a62;
  *(undefined2 *)((longlong)puStack_60 + 0x5c) = 0x2974;
  *(undefined1 *)((longlong)puStack_60 + 0x5e) = 0x3b;
  *(undefined1 *)((longlong)puStack_60 + 0x5f) = 0;
  (**(code **)(*plVar1 + 0x60))(plVar1,auStack_40,&puStack_60);
  if (cStack_18 != '\0') {
    FUN_14063c130(auStack_38);
  }
  if (0xf < uStack_48) {
    if (0xfff < uStack_48 + 1) {
      if (0x1f < (ulonglong)((longlong)puStack_60 + (-8 - puStack_60[-1]))) {
        uStack_78 = 0;
                    /* WARNING: Subroutine does not return */
        FUN_141770bb8(0,0,0,0);
      }
    }
    thunk_FUN_1417db760();
  }
  return;
}

