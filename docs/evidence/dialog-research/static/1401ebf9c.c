/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1401ebf9c(undefined8 param_1,float *param_2,float *param_3,int param_4,undefined8 *param_5,
                  int param_6,int param_7,float param_8,float param_9,char param_10)

{
  longlong lVar1;
  undefined8 uVar2;
  undefined8 uVar3;
  longlong lVar4;
  float *pfVar5;
  longlong lVar6;
  longlong lVar7;
  int iVar8;
  float fVar9;
  undefined4 uVar10;
  float fVar11;
  undefined1 auStack_188 [32];
  undefined1 *local_168;
  float *local_160;
  undefined4 local_158;
  int local_148 [2];
  undefined4 local_140 [2];
  undefined8 local_138;
  float local_128;
  float local_124;
  float local_120;
  float local_11c;
  float local_118;
  float local_114;
  float local_110;
  float local_10c;
  undefined8 local_108;
  float local_100;
  float local_fc;
  float local_f8;
  float local_f4;
  float local_f0;
  float local_ec;
  float local_e8;
  float local_e4;
  float local_d8;
  float local_d4;
  undefined8 local_c8;
  undefined8 *local_c0;
  undefined1 local_b8;
  undefined7 uStack_b7;
  undefined8 local_a8;
  ulonglong local_a0;
  undefined1 local_98;
  undefined7 uStack_97;
  undefined8 local_88;
  ulonglong local_80;
  ulonglong local_78;
  
  local_c8 = 0xfffffffffffffffe;
  local_78 = DAT_1403fff60 ^ (ulonglong)auStack_188;
  local_c0 = param_5;
  local_100 = param_8;
  local_80 = 0xf;
  lVar4 = 0;
  local_88 = 0;
  local_98 = 0;
  iVar8 = 1;
  local_148[0] = param_4;
  local_108 = param_1;
  FUN_140004e60(&local_98,&DAT_140352e74,1);
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8 = 0;
  FUN_140004e60(&local_b8,&DAT_1403531c0,4);
  FUN_140092394(&local_b8,&local_98,param_5);
  if (0xf < local_a0) {
    FUN_140004184(CONCAT71(uStack_b7,local_b8),local_a0 + 1,1);
  }
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8 = 0;
  if (0xf < local_80) {
    FUN_140004184(CONCAT71(uStack_97,local_98),local_80 + 1,1);
  }
  DAT_14040b494 = DAT_14040b494 + ((0x4c - DAT_14040b490) - (int)DAT_14040b498);
  if (local_148[0] == 1) {
    FUN_1400302f0(local_148,local_140,0x41500000);
  }
  else {
    FUN_1401e36cc(local_148,local_140);
    if (DAT_14040b498 < 5.9375) {
      DAT_14040b494 = DAT_14040b494 - DAT_14040b490;
    }
  }
  local_118 = 0.0;
  local_114 = 0.0;
  lVar6 = (longlong)local_148[0];
  lVar1 = FUN_1400a2050();
  local_160 = &local_118;
  local_168 = (undefined1 *)CONCAT44(local_168._4_4_,local_140[0]);
  FUN_14005da08(lVar6 * 400 + 0x3a0 + lVar1,param_3,param_5,0);
  local_124 = param_2[1];
  if (param_6 == 5) {
    local_120 = *param_3 * 0.5;
  }
  else {
    local_120 = *param_2 + 10.0;
    iVar8 = -((int)DAT_14040b490 + (int)DAT_14040b498);
  }
  DAT_14040b494 = DAT_14040b494 + iVar8;
  if (DAT_14040b498 < 89.7596) {
    DAT_14040b494 = DAT_14040b494 - DAT_14040b490;
  }
  uVar2 = local_108;
  lVar1 = lVar4;
  local_128 = local_120;
  local_11c = local_124;
  if (0 < param_7) {
    uVar2 = FUN_1400a20d8();
    uVar3 = FUN_140278860(uVar2,param_7);
    uVar2 = local_108;
    local_138 = (undefined1 *)CONCAT44(local_11c,local_120);
    local_168 = (undefined1 *)((ulonglong)local_168 & 0xffffffffffffff00);
    lVar1 = FUN_1401ea29c(uVar3,local_108,&local_138,0);
  }
  fVar9 = local_100;
  if (0 < (int)local_100) {
    uVar3 = FUN_1400a20d8();
    uVar3 = FUN_140278860(uVar3,fVar9);
    local_138 = (undefined1 *)CONCAT44(local_11c,local_120);
    local_168 = (undefined1 *)((ulonglong)local_168 & 0xffffffffffffff00);
    lVar4 = FUN_1401ea29c(uVar3,uVar2,&local_138,0);
  }
  lVar7 = (longlong)local_148[0];
  lVar6 = FUN_1400a6e18();
  fVar11 = local_118 + 10.0;
  fVar9 = (float)FUN_14005ef08(lVar7 * 400 + 0x3a0 + lVar6,local_140[0]);
  if (*param_3 - fVar9 <= fVar11) {
    lVar7 = (longlong)local_148[0];
    lVar6 = FUN_1400a6e18();
    local_118 = (float)FUN_14005ef08(lVar7 * 400 + 0x3a0 + lVar6,local_140[0]);
    local_118 = *param_3 - local_118;
  }
  else {
    local_118 = local_118 + 10.0;
  }
  *param_3 = local_118;
  param_3[1] = local_114;
  local_138 = &local_98;
  local_80 = 0xf;
  local_88 = 0;
  local_98 = 0;
  FUN_140004d38(&local_98,param_5,0,0xffffffffffffffff);
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8 = 0;
  FUN_140004e60(&local_b8,"label",5);
  local_e8 = local_118;
  local_e4 = local_114;
  local_d8 = local_128;
  local_d4 = local_124;
  local_158 = 0;
  local_160 = (float *)CONCAT44(local_160._4_4_,0x3f800000);
  local_168 = &local_98;
  uVar2 = FUN_140021ebc(uVar2,&local_b8,&local_d8,&local_e8);
  DAT_14040b498 = DAT_14040b498 + 7.0;
  FUN_14002a7c4(uVar2,local_148[0],local_140[0]);
  FUN_14002ac50(uVar2,param_6);
  if (DAT_14040b498 < 168.225) {
    DAT_14040b494 = DAT_14040b494 - DAT_14040b490;
  }
  if (lVar1 == 0) {
    if (lVar4 == 0) goto LAB_1401ec7fb;
    lVar7 = (longlong)local_148[0];
    lVar6 = FUN_1400a6e18();
    uVar10 = FUN_14005ef08(lVar7 * 400 + 0x3a0 + lVar6,local_140[0]);
    local_138 = (undefined1 *)CONCAT44(uVar10,0x44800000);
    FUN_14002d574(lVar4,&local_138,1,0);
    DAT_14040b498 = DAT_14040b498 + 1.0;
    if (param_10 == '\0') {
      pfVar5 = (float *)FUN_14002f180(&local_138,lVar4);
      local_128 = local_128 + *pfVar5;
      fVar9 = (float)FUN_1400910dc(0x41800000);
      local_128 = local_128 + fVar9;
      FUN_14002f3ec(uVar2,&local_128);
      DAT_14040b498 = DAT_14040b498 + 103864.0;
    }
  }
  else {
    lVar7 = (longlong)local_148[0];
    lVar6 = FUN_1400a6e18();
    uVar10 = FUN_14005ef08(lVar7 * 400 + 0x3a0 + lVar6,local_140[0]);
    local_138 = (undefined1 *)CONCAT44(uVar10,0x44800000);
    FUN_14002d574(lVar1,&local_138,1,0);
    if (param_10 == '\0') {
      pfVar5 = (float *)FUN_14002f180(&local_138,lVar1);
      local_128 = local_128 + *pfVar5;
      fVar9 = (float)FUN_1400910dc(0x41800000);
      local_128 = local_128 + fVar9;
      FUN_14002f3ec(uVar2,&local_128);
      DAT_14040b494 = DAT_14040b494 + 1;
    }
  }
  if (lVar4 != 0) {
    lVar7 = (longlong)local_148[0];
    lVar6 = FUN_1400a6e18();
    uVar10 = FUN_14005ef08(lVar7 * 400 + 0x3a0 + lVar6,local_140[0]);
    local_138 = (undefined1 *)CONCAT44(uVar10,0x44800000);
    FUN_14002d574(lVar4,&local_138,1,0);
  }
  if (lVar1 == 0) {
    if (lVar4 == 0) goto LAB_1401ec7fb;
    FUN_14002f4b0(&local_138,lVar4);
    local_10c = local_138._4_4_ * param_9;
    local_110 = (float)local_138 * param_9;
    if (DAT_14040b498 < 53.3083) {
      DAT_14040b494 = DAT_14040b494 - DAT_14040b490;
    }
    FUN_14002f584(lVar4,&local_110);
    if (param_10 != '\0') {
      pfVar5 = (float *)FUN_14002f180(&local_f8,uVar2);
      local_120 = local_120 + *pfVar5 + 10.0;
      FUN_14002f3ec(lVar4,&local_120);
      goto LAB_1401ec7cc;
    }
LAB_1401ec7d6:
    lVar1 = lVar4;
    if (lVar4 == 0) goto LAB_1401ec7fb;
  }
  else {
    FUN_14002f4b0(&local_108,lVar1);
    local_fc = local_108._4_4_ * param_9;
    local_100 = (float)local_108 * param_9;
    local_ec = local_fc * 0.6;
    local_f0 = local_100 * 0.6;
    FUN_14002f584(lVar1,&local_100);
    if (param_10 != '\0') {
      pfVar5 = (float *)FUN_14002f180(&local_138,uVar2);
      local_120 = local_120 + *pfVar5 + 10.0;
      FUN_14002f3ec(lVar1,&local_120);
    }
    if (lVar4 != 0) {
      DAT_14040b494 = DAT_14040b494 + 1;
      FUN_14002f584(lVar4,&local_f0);
      FUN_14002f180(&local_f8,lVar1);
      FUN_14002f180(&local_110,lVar4);
      local_138 = (undefined1 *)
                  CONCAT44(local_11c + (local_f4 - local_10c) * 0.5,
                           (local_f8 - local_110) * 0.5 + local_120);
      FUN_14002f3ec(lVar4,&local_138);
      if (DAT_14040b498 < 194.121) {
        DAT_14040b494 = DAT_14040b494 - DAT_14040b490;
      }
    }
LAB_1401ec7cc:
    if (lVar1 == 0) goto LAB_1401ec7d6;
  }
  lVar4 = FUN_14002f180(&local_138,lVar1);
  param_2[1] = *(float *)(lVar4 + 4) + param_2[1];
LAB_1401ec7fb:
  if (0xf < (ulonglong)param_5[3]) {
    FUN_140004184(*param_5,param_5[3] + 1,1);
  }
  param_5[3] = 0xf;
  param_5[2] = 0;
  if (0xf < (ulonglong)param_5[3]) {
    param_5 = (undefined8 *)*param_5;
  }
  *(undefined1 *)param_5 = 0;
  return;
}
