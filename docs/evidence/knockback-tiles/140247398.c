/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140247398(longlong param_1,longlong param_2)

{
  short sVar1;
  longlong lVar2;
  undefined8 uVar3;
  undefined8 uVar4;
  undefined8 uVar5;
  undefined8 uVar6;
  undefined1 auStack_188 [32];
  undefined1 local_168 [8];
  undefined8 local_160;
  undefined1 local_158;
  undefined7 uStack_157;
  undefined8 local_148;
  ulonglong local_140;
  undefined1 local_138;
  undefined7 uStack_137;
  undefined8 local_128;
  ulonglong local_120;
  undefined1 local_118;
  undefined7 uStack_117;
  undefined8 local_108;
  ulonglong local_100;
  undefined1 local_f8;
  undefined7 uStack_f7;
  undefined8 local_e8;
  ulonglong local_e0;
  undefined1 local_d8;
  undefined7 uStack_d7;
  undefined8 local_c8;
  ulonglong local_c0;
  undefined1 local_b8;
  undefined7 uStack_b7;
  undefined8 local_a8;
  ulonglong local_a0;
  undefined1 local_98;
  undefined7 uStack_97;
  undefined8 local_88;
  ulonglong local_80;
  undefined1 local_78;
  undefined7 uStack_77;
  undefined8 local_68;
  ulonglong local_60;
  undefined8 local_58 [3];
  ulonglong local_40;
  ulonglong local_38;
  
  local_160 = 0xfffffffffffffffe;
  local_38 = DAT_1403fff60 ^ (ulonglong)auStack_188;
  if (*(int *)(param_1 + 0x1e0) != 0) {
    return;
  }
  if ((param_2 != 0) && (sVar1 = FUN_140292ca0(param_2), sVar1 == 0x18fe)) {
    FUN_14028f8e4(param_2,local_168);
    if (DAT_14040b7b0 < 199.545) {
      DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
    }
    FUN_1400b8fb4(param_1 + 0x3c8,1,local_168);
  }
  *(undefined4 *)(param_1 + 0x1e0) = 2;
  FUN_140245554(param_1,0);
  if (param_2 == 0) {
    local_140 = 0xf;
    local_148 = 0;
    local_158 = 0;
    FUN_140004e60(&local_158,"action|respawn_spike\n",0x15);
    lVar2 = FUN_1400a6e18();
    FUN_14028503c(2,&local_158,*(undefined8 *)(*(longlong *)(lVar2 + 0x1010) + 0xe8));
    if (local_140 < 0x10) goto LAB_1402476d8;
    local_58[0] = CONCAT71(uStack_157,local_158);
    local_40 = local_140;
  }
  else {
    FUN_140292c14(param_2);
    uVar6 = FUN_1401c2080(local_58,&DAT_140360964);
    uVar3 = FUN_140031558(&local_78,*(undefined1 *)(param_2 + 0xb));
    uVar4 = FUN_1401c2080(&local_98,&DAT_140360984);
    uVar5 = FUN_140031558(&local_b8,*(undefined1 *)(param_2 + 10));
    uVar5 = FUN_1400118c4(&local_d8,"action|respawn_spike\ntileX|",uVar5);
    uVar4 = FUN_14006b57c(&local_f8,uVar5,uVar4);
    uVar4 = FUN_1400313b0(&local_118,uVar4,"tileY|");
    uVar3 = FUN_14006b57c(&local_138,uVar4,uVar3);
    uVar6 = FUN_14006b57c(&local_158,uVar3,uVar6);
    lVar2 = FUN_1400a6e18();
    FUN_14028503c(2,uVar6,*(undefined8 *)(*(longlong *)(lVar2 + 0x1010) + 0xe8));
    if (0xf < local_140) {
      FUN_140004184(CONCAT71(uStack_157,local_158),local_140 + 1,1);
    }
    local_140 = 0xf;
    local_148 = 0;
    local_158 = 0;
    if (0xf < local_120) {
      FUN_140004184(CONCAT71(uStack_137,local_138),local_120 + 1,1);
    }
    local_120 = 0xf;
    local_128 = 0;
    local_138 = 0;
    if (0xf < local_100) {
      FUN_140004184(CONCAT71(uStack_117,local_118),local_100 + 1,1);
    }
    local_100 = 0xf;
    local_108 = 0;
    local_118 = 0;
    if (0xf < local_e0) {
      FUN_140004184(CONCAT71(uStack_f7,local_f8),local_e0 + 1,1);
    }
    local_e0 = 0xf;
    local_e8 = 0;
    local_f8 = 0;
    if (0xf < local_c0) {
      FUN_140004184(CONCAT71(uStack_d7,local_d8),local_c0 + 1,1);
    }
    local_c0 = 0xf;
    local_c8 = 0;
    local_d8 = 0;
    if (0xf < local_a0) {
      FUN_140004184(CONCAT71(uStack_b7,local_b8),local_a0 + 1,1);
    }
    local_a0 = 0xf;
    local_a8 = 0;
    local_b8 = 0;
    if (0xf < local_80) {
      FUN_140004184(CONCAT71(uStack_97,local_98),local_80 + 1,1);
    }
    local_80 = 0xf;
    local_88 = 0;
    local_98 = 0;
    if (0xf < local_60) {
      FUN_140004184(CONCAT71(uStack_77,local_78),local_60 + 1,1);
    }
    local_60 = 0xf;
    local_68 = 0;
    local_78 = 0;
    if (local_40 < 0x10) goto LAB_1402476d8;
  }
  FUN_140004184(local_58[0],local_40 + 1,1);
LAB_1402476d8:
  uVar6 = FUN_1400a6e70();
  FUN_1401aa7cc(uVar6);
  return;
}
