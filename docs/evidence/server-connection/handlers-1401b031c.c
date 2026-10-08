
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1401b031c(undefined8 param_1,int *param_2)

{
  int iVar1;
  int iVar2;
  int iVar3;
  longlong lVar4;
  undefined8 uVar5;
  int *piVar6;
  undefined1 auStack_168 [32];
  undefined8 local_148;
  undefined4 local_140;
  undefined1 local_138 [16];
  undefined8 local_128;
  undefined8 local_120;
  longlong local_118 [3];
  undefined8 local_100;
  undefined1 *local_f8;
  undefined1 *local_f0;
  undefined1 local_e8 [56];
  undefined1 local_b0;
  undefined7 uStack_af;
  undefined8 local_a0;
  ulonglong local_98;
  undefined1 local_90;
  undefined7 uStack_8f;
  undefined8 local_80;
  ulonglong local_78;
  undefined1 local_70;
  undefined7 uStack_6f;
  undefined8 local_60;
  ulonglong local_58;
  undefined1 local_50;
  undefined7 uStack_4f;
  undefined8 local_40;
  ulonglong local_38;
  ulonglong local_30;

  local_100 = 0xfffffffffffffffe;
  local_30 = DAT_1403fff60 ^ (ulonglong)auStack_168;
  if (*param_2 == 0) {
    *param_2 = 9;
    param_2[4] = 0;
    if (*(longlong *)(param_2 + 0x10) != 0) {
      FUN_14000b018();
    }
  }
  iVar1 = param_2[4];
  piVar6 = param_2 + 0x12;
  if (*piVar6 == 0) {
    *piVar6 = 9;
    param_2[0x16] = 0;
    if (*(longlong *)(param_2 + 0x22) != 0) {
      FUN_14000b018(*(longlong *)(param_2 + 0x22),piVar6);
    }
  }
  iVar2 = param_2[0x16];
  piVar6 = param_2 + 0x24;
  if (*piVar6 == 0) {
    *piVar6 = 9;
    param_2[0x28] = 0;
    if (*(longlong *)(param_2 + 0x34) != 0) {
      FUN_14000b018(*(longlong *)(param_2 + 0x34),piVar6);
    }
  }
  iVar3 = param_2[0x28];
  local_38 = 0xf;
  local_40 = 0;
  local_50 = 0;
  FUN_140004d38(&local_50,param_2 + 0x3e,0,0xffffffffffffffff);
  local_98 = 0xf;
  local_a0 = 0;
  local_b0 = 0;
  FUN_140004e60(&local_b0,&DAT_14034a5d4,1);
  FUN_14008d238(local_118,&local_50,&local_b0);
  if (0xf < local_98) {
    FUN_140004184(CONCAT71(uStack_af,local_b0),local_98 + 1,1);
  }
  local_98 = 0xf;
  local_a0 = 0;
  local_b0 = 0;
  local_58 = 0xf;
  local_60 = 0;
  local_70 = 0;
  FUN_140004d38(&local_70,local_118[0],0,0xffffffffffffffff);
  local_78 = 0xf;
  local_80 = 0;
  local_90 = 0;
  FUN_140004d38(&local_90,local_118[0] + 0x20,0,0xffffffffffffffff);
  piVar6 = param_2 + 0x48;
  if (*piVar6 == 0) {
    *piVar6 = 9;
    param_2[0x4c] = 0;
    if (*(longlong *)(param_2 + 0x58) != 0) {
      FUN_14000b018(*(longlong *)(param_2 + 0x58),piVar6);
    }
  }
  lVar4 = FUN_1400a6e18();
  *(int *)(*(longlong *)(lVar4 + 0x1010) + 0x150) = param_2[0x4c];
  if (DAT_14040b380 < 110.22) {
    DAT_14040b37c = DAT_14040b37c - DAT_14040b378;
  }
  FUN_1402cbb80(local_e8,0,0x38);
  local_e8[0] = 0x1a;
  lVar4 = FUN_1400a6e18();
  local_148 = *(undefined8 *)(*(longlong *)(lVar4 + 0x1010) + 0xe8);
  local_140 = 1;
  FUN_14028569c(4,local_e8,0x38,0);
  lVar4 = FUN_1400a6e18();
  FUN_1401c5778(*(undefined8 *)(lVar4 + 0x1010));
  lVar4 = FUN_1400a6e88();
  *(undefined1 *)(lVar4 + 0x124) = 0;
  uVar5 = FUN_1400a6e88();
  FUN_1401c87ac(uVar5,iVar3,iVar2);
  local_f8 = &local_b0;
  local_f0 = local_138;
  local_98 = 0xf;
  local_a0 = 0;
  local_b0 = 0;
  FUN_140004d38(&local_b0,&local_90,0,0xffffffffffffffff);
  local_120 = 0xf;
  local_128 = 0;
  local_138[0] = 0;
  FUN_140004d38(local_138,&local_70,0,0xffffffffffffffff);
  uVar5 = FUN_1400a6e88();
  FUN_1401c54c4(uVar5,local_138,iVar1,&local_b0);
  DAT_14040b37c = DAT_14040b37c + 7;
  if (0xf < local_78) {
    FUN_140004184(CONCAT71(uStack_8f,local_90),local_78 + 1,1);
  }
  local_78 = 0xf;
  local_80 = 0;
  local_90 = 0;
  if (0xf < local_58) {
    FUN_140004184(CONCAT71(uStack_6f,local_70),local_58 + 1,1);
  }
  local_58 = 0xf;
  local_60 = 0;
  local_70 = 0;
  FUN_14000bc94(local_118);
  if (0xf < local_38) {
    FUN_140004184(CONCAT71(uStack_4f,local_50),local_38 + 1,1);
  }
  return;
}
