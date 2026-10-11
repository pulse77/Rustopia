/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1401a9bfc(longlong param_1,longlong param_2)

{
  char cVar1;
  undefined4 uVar2;
  int iVar3;
  longlong lVar4;
  longlong lVar5;
  undefined8 uVar6;
  undefined1 auStack_e8 [32];
  undefined8 local_c8;
  undefined4 local_c0;
  undefined1 local_b8;
  float local_a8;
  float local_a4;
  undefined1 local_98 [8];
  undefined8 local_90;
  undefined1 local_88 [20];
  undefined4 local_74;
  float local_70;
  float local_6c;
  int local_5c;
  undefined1 local_50;
  undefined7 uStack_4f;
  undefined8 local_40;
  ulonglong local_38;
  ulonglong local_30;

  local_90 = 0xfffffffffffffffe;
  local_30 = DAT_1403fff60 ^ (ulonglong)auStack_e8;
  if (((*(int *)(param_2 + 0x1c) == 0) && (*(longlong *)(param_1 + 0x180) != 0)) &&
     (lVar4 = FUN_140246ce0(), *(short *)(lVar4 + 8) != 0x10a4)) {
    local_a4 = *(float *)(param_2 + 0xc) + 8.0;
    local_a8 = *(float *)(param_2 + 8) + 8.0;
    lVar4 = FUN_14029f384(*(longlong *)(param_1 + 0x128) + 0x10,&local_a8);
    if (lVar4 != 0) {
      cVar1 = FUN_14028e780(lVar4,*(undefined4 *)(*(longlong *)(param_1 + 0x180) + 0x1e4),
                            *(undefined8 *)(param_1 + 0x128),1);
      if (cVar1 != '\0') {
        DAT_14040b37c = DAT_14040b37c + 1;
        return;
      }
      cVar1 = FUN_14028f16c(lVar4);
      if ((cVar1 != '\0') &&
         (lVar5 = FUN_1400a6e70(), *(char *)(*(longlong *)(lVar5 + 0x180) + 0x222) == '\0')) {
        uVar6 = *(undefined8 *)(param_1 + 0x128);
        lVar5 = FUN_1400a6e70();
        cVar1 = FUN_1402928b8(lVar4,*(undefined4 *)(*(longlong *)(lVar5 + 0x180) + 0x1e4),uVar6);
        if (cVar1 == '\0') {
          return;
        }
      }
      lVar4 = FUN_140246ce0(*(undefined8 *)(param_1 + 0x180));
      if ((*(short *)(lVar4 + 4) == 0x1be2) && (*(short *)(param_2 + 0x10) != 0x70)) {
        return;
      }
      lVar4 = FUN_140246ce0(*(undefined8 *)(param_1 + 0x180));
      if ((((*(short *)(lVar4 + 10) == 0x2070) && (*(short *)(param_2 + 0x10) != 0x70)) &&
          (*(uint *)(param_1 + 0x110) != 0)) &&
         (*(uint *)(param_1 + 0x110) != (uint)*(ushort *)(param_2 + 0x10))) {
        return;
      }
    }
    uVar6 = FUN_1400a2050();
    uVar2 = FUN_1400077e8(uVar6);
    uVar2 = FUN_140008a88(uVar2);
    *(undefined4 *)(param_2 + 0x1c) = uVar2;
    lVar4 = FUN_1400a6e70();
    cVar1 = FUN_14028a7e4(lVar4 + 0x1b0,*(undefined2 *)(param_2 + 0x10),local_98);
    if (cVar1 == '\0') {
      lVar4 = FUN_1400a6e70();
      iVar3 = FUN_140289f08(lVar4 + 0x1b0,*(undefined2 *)(param_2 + 0x10));
      if (iVar3 == 0) {
        local_a4 = *(float *)(param_2 + 0xc) + 8.0;
        local_a8 = *(float *)(param_2 + 8) + 8.0;
        lVar4 = FUN_14029f384(*(longlong *)(param_1 + 0x128) + 0x10,&local_a8);
        if (lVar4 == 0) {
          return;
        }
        local_38 = 0xf;
        local_40 = 0;
        local_50 = 0;
        FUN_140004e60(&local_50,"`4(Backpack full)``",0x13);
        local_b8 = 0;
        local_c0 = 2;
        local_c8 = CONCAT71(local_c8._1_7_,1);
        FUN_1402a3dc8(param_1 + 0x188,lVar4,&local_50,0);
      }
      else {
        if (DAT_14040b380 < 55.9198) {
          DAT_14040b37c = DAT_14040b37c - DAT_14040b378;
        }
        local_a4 = *(float *)(param_2 + 0xc) + 8.0;
        local_a8 = *(float *)(param_2 + 8) + 8.0;
        lVar4 = FUN_14029f384(*(longlong *)(param_1 + 0x128) + 0x10,&local_a8);
        if (lVar4 == 0) {
          return;
        }
        local_38 = 0xf;
        local_40 = 0;
        local_50 = 0;
        FUN_140004e60(&local_50,"`!(item maxed)``",0x10);
        local_b8 = 0;
        local_c0 = 2;
        local_c8 = CONCAT71(local_c8._1_7_,1);
        FUN_1402a3dc8(param_1 + 0x188,lVar4,&local_50,0);
      }
      if (0xf < local_38) {
        FUN_140004184(CONCAT71(uStack_4f,local_50),local_38 + 1,1);
      }
    }
    else {
      local_38 = 0xf;
      local_40 = 0;
      local_50 = 0;
      FUN_140004e60(&local_50,"audio/object_collect.wav",0x18);
      local_a8 = *(float *)(param_2 + 8) + 8.0;
      local_a4 = *(float *)(param_2 + 0xc) + 8.0;
      FUN_1401a8bf8(param_1,&local_a8,&local_50);
      FUN_140244980(*(undefined8 *)(param_1 + 0x180),0x4000);
      FUN_1402cbb80(local_88,0,0x38);
      local_88[0] = 0xb;
      local_74 = *(undefined4 *)(param_2 + 0x14);
      local_70 = *(float *)(*(longlong *)(param_1 + 0x180) + 8);
      local_6c = *(float *)(*(longlong *)(param_1 + 0x180) + 0xc);
      DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
      local_5c = (int)local_6c + (int)local_70 + 4;
      lVar4 = FUN_1400a6e18();
      local_c0 = 1;
      local_c8 = *(undefined8 *)(*(longlong *)(lVar4 + 0x1010) + 0xe8);
      FUN_14028569c(4,local_88,0x38,0);
    }
  }
  return;
}
