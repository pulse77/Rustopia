/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

longlong FUN_1400218e8(longlong param_1,float *param_2,undefined4 param_3,int param_4)

{
  longlong lVar1;
  float fVar2;
  float fVar3;
  float fVar4;
  float fVar5;
  undefined8 uVar6;
  longlong lVar7;
  longlong lVar8;
  undefined4 *puVar9;
  undefined1 auStack_a8 [32];
  void *local_88;
  undefined8 local_80;
  undefined1 local_78;
  undefined7 uStack_77;
  undefined8 local_68;
  ulonglong local_60;
  ulonglong local_58;

  local_80 = 0xfffffffffffffffe;
  local_58 = DAT_1403fff60 ^ (ulonglong)auStack_a8;
  if (param_1 == 0) {
    local_88 = operator_new(0x160);
    if (local_88 == (void *)0x0) {
      lVar7 = 0;
    }
    else {
      lVar7 = FUN_14001d79c(local_88);
    }
  }
  else {
    local_88 = operator_new(0x160);
    uVar6 = 0;
    if (local_88 != (void *)0x0) {
      uVar6 = FUN_14001d79c(local_88);
    }
    lVar7 = FUN_14001daa8(param_1,uVar6);
  }
  local_88 = operator_new(0x138);
  uVar6 = 0;
  if (local_88 != (void *)0x0) {
    uVar6 = FUN_1400404fc(local_88);
  }
  lVar8 = FUN_14001e3b0(lVar7,uVar6);
  local_60 = 0xf;
  local_68 = 0;
  local_78 = 0;
  FUN_140004e60(&local_78,"pos2d",5);
  fVar2 = param_2[1];
  fVar3 = *param_2;
  lVar1 = lVar7 + 0x88;
  puVar9 = (undefined4 *)FUN_14006a64c(lVar1,&local_78);
  *puVar9 = 3;
  puVar9[4] = fVar3;
  puVar9[5] = fVar2;
  if (*(longlong *)(puVar9 + 0x10) != 0) {
    FUN_14000b018(*(longlong *)(puVar9 + 0x10),puVar9);
  }
  if (0xf < local_60) {
    FUN_140004184(CONCAT71(uStack_77,local_78),local_60 + 1,1);
  }
  local_60 = 0xf;
  local_68 = 0;
  local_78 = 0;
  FUN_140004e60(&local_78,"size2d",6);
  fVar2 = param_2[3];
  fVar3 = param_2[1];
  fVar4 = param_2[2];
  fVar5 = *param_2;
  puVar9 = (undefined4 *)FUN_14006a64c(lVar1,&local_78);
  *puVar9 = 3;
  puVar9[4] = fVar4 - fVar5;
  puVar9[5] = fVar2 - fVar3;
  if (*(longlong *)(puVar9 + 0x10) != 0) {
    FUN_14000b018(*(longlong *)(puVar9 + 0x10),puVar9);
  }
  if (0xf < local_60) {
    FUN_140004184(CONCAT71(uStack_77,local_78),local_60 + 1,1);
  }
  local_60 = 0xf;
  local_68 = 0;
  local_78 = 0;
  FUN_140004e60(&local_78,"color",5);
  puVar9 = (undefined4 *)FUN_14006a64c(lVar1,&local_78);
  *puVar9 = 5;
  puVar9[4] = param_3;
  if (*(longlong *)(puVar9 + 0x10) != 0) {
    FUN_14000b018(*(longlong *)(puVar9 + 0x10),puVar9);
  }
  if (0xf < local_60) {
    FUN_140004184(CONCAT71(uStack_77,local_78),local_60 + 1,1);
  }
  if (param_4 != 0) {
    local_60 = 0xf;
    local_68 = 0;
    local_78 = 0;
    FUN_140004e60(&local_78,"visualStyle",0xb);
    puVar9 = (undefined4 *)FUN_14006a64c(lVar8 + 0x48,&local_78);
    *puVar9 = 5;
    puVar9[4] = param_4;
    if (*(longlong *)(puVar9 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(puVar9 + 0x10),puVar9);
    }
    if (0xf < local_60) {
      FUN_140004184(CONCAT71(uStack_77,local_78),local_60 + 1,1);
    }
  }
  return lVar7;
}
