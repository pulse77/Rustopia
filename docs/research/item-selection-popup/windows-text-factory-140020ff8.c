/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

longlong FUN_140020ff8(longlong param_1,undefined8 *param_2,undefined4 param_3,undefined4 param_4,
                      undefined8 *param_5)

{
  void *pvVar1;
  undefined8 uVar2;
  longlong lVar3;
  undefined8 uVar4;
  longlong lVar5;
  undefined4 *puVar6;
  undefined1 auStack_f8 [32];
  void *local_d8;
  void *local_d0;
  undefined1 local_c8 [16];
  undefined8 local_b8;
  undefined8 local_b0;
  undefined1 local_a8 [16];
  undefined8 local_98;
  undefined8 local_90;
  undefined8 local_88;
  undefined8 *local_80;
  undefined8 *local_78;
  undefined1 local_70;
  undefined7 uStack_6f;
  undefined8 local_60;
  ulonglong local_58;
  ulonglong local_50;

  local_88 = 0xfffffffffffffffe;
  local_50 = DAT_1403fff60 ^ (ulonglong)auStack_f8;
  local_78 = param_5;
  uVar4 = 0;
  local_80 = param_2;
  if (param_1 == 0) {
    pvVar1 = operator_new(0x160);
    local_d8 = pvVar1;
    if (pvVar1 == (void *)0x0) {
      lVar3 = 0;
    }
    else {
      local_90 = 0xf;
      local_98 = 0;
      local_a8[0] = 0;
      FUN_140004d38(local_a8,param_2,0,0xffffffffffffffff);
      lVar3 = FUN_14001d394(pvVar1,local_a8);
    }
  }
  else {
    pvVar1 = operator_new(0x160);
    uVar2 = uVar4;
    local_d0 = pvVar1;
    if (pvVar1 != (void *)0x0) {
      local_b0 = 0xf;
      local_b8 = 0;
      local_c8[0] = 0;
      FUN_140004d38(local_c8,param_2,0,0xffffffffffffffff);
      uVar2 = FUN_14001d394(pvVar1,local_c8);
    }
    lVar3 = FUN_14001daa8(param_1,uVar2);
  }
  local_d8 = operator_new(0x150);
  if (local_d8 != (void *)0x0) {
    uVar4 = FUN_14004c39c(local_d8);
  }
  lVar5 = FUN_14001e3b0(lVar3,uVar4);
  local_58 = 0xf;
  local_60 = 0;
  local_70 = 0;
  FUN_140004e60(&local_70,&DAT_140325ab4,4);
  uVar4 = FUN_14006a64c(lVar5 + 0x48,&local_70);
  FUN_1400985f0(uVar4,param_5);
  if (0xf < local_58) {
    FUN_140004184(CONCAT71(uStack_6f,local_70),local_58 + 1,1);
  }
  local_58 = 0xf;
  local_60 = 0;
  local_70 = 0;
  FUN_140004e60(&local_70,"pos2d",5);
  puVar6 = (undefined4 *)FUN_14006a64c(lVar3 + 0x88,&local_70);
  *puVar6 = 3;
  puVar6[4] = param_3;
  puVar6[5] = param_4;
  if (*(longlong *)(puVar6 + 0x10) != 0) {
    FUN_14000b018(*(longlong *)(puVar6 + 0x10),puVar6);
  }
  if (0xf < local_58) {
    FUN_140004184(CONCAT71(uStack_6f,local_70),local_58 + 1,1);
  }
  if (0xf < (ulonglong)param_2[3]) {
    FUN_140004184(*param_2,param_2[3] + 1,1);
  }
  param_2[3] = 0xf;
  param_2[2] = 0;
  if (0xf < (ulonglong)param_2[3]) {
    param_2 = (undefined8 *)*param_2;
  }
  *(undefined1 *)param_2 = 0;
  if (0xf < (ulonglong)param_5[3]) {
    FUN_140004184(*param_5,param_5[3] + 1,1);
  }
  param_5[3] = 0xf;
  param_5[2] = 0;
  if (0xf < (ulonglong)param_5[3]) {
    param_5 = (undefined8 *)*param_5;
  }
  *(undefined1 *)param_5 = 0;
  return lVar3;
}
