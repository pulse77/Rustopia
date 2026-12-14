/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1401eb8d4(undefined1 *param_1,float *param_2,float *param_3,int param_4,undefined8 *param_5
                  ,int param_6,int param_7,int param_8)

{
  float fVar1;
  longlong lVar2;
  undefined8 uVar3;
  longlong lVar4;
  undefined1 *puVar5;
  float *pfVar6;
  longlong lVar7;
  undefined1 *puVar8;
  float fVar9;
  float fVar10;
  undefined1 auStack_148 [32];
  undefined1 *local_128;
  float *local_120;
  undefined4 local_118;
  float local_108;
  float local_104;
  int local_100 [2];
  undefined4 local_f8 [2];
  float local_f0;
  float local_ec;
  float local_e8;
  float local_e4;
  undefined1 *local_d8;
  float local_d0;
  float local_cc;
  undefined8 local_c0;
  undefined8 *local_b8;
  undefined1 local_b0;
  undefined7 uStack_af;
  undefined8 local_a0;
  ulonglong local_98;
  undefined1 local_90;
  undefined7 uStack_8f;
  undefined8 local_80;
  ulonglong local_78;
  ulonglong local_70;
  
  local_c0 = 0xfffffffffffffffe;
  local_70 = DAT_1403fff60 ^ (ulonglong)auStack_148;
  local_b8 = param_5;
  local_78 = 0xf;
  lVar4 = 0;
  local_80 = 0;
  local_90 = 0;
  local_100[0] = param_4;
  local_d8 = param_1;
  FUN_140004e60(&local_90,&DAT_140352e54,1);
  local_98 = 0xf;
  local_a0 = 0;
  local_b0 = 0;
  FUN_140004e60(&local_b0,&DAT_140352f98,4);
  FUN_140092394(&local_b0,&local_90,param_5);
  if (0xf < local_98) {
    FUN_140004184(CONCAT71(uStack_af,local_b0),local_98 + 1,1);
  }
  local_98 = 0xf;
  local_a0 = 0;
  local_b0 = 0;
  if (0xf < local_78) {
    FUN_140004184(CONCAT71(uStack_8f,local_90),local_78 + 1,1);
  }
  fVar1 = *param_3;
  if (local_100[0] == 1) {
    DAT_14040b498 = DAT_14040b498 + 28656.2;
    FUN_1400302f0(local_100,local_f8,0x41500000);
    DAT_14040b494 = DAT_14040b494 + 1;
  }
  else {
    FUN_1401e36cc(local_100,local_f8);
    if (DAT_14040b498 < 131.58) {
      DAT_14040b494 = DAT_14040b494 - DAT_14040b490;
    }
  }
  local_f0 = 0.0;
  local_ec = 0.0;
  lVar7 = (longlong)local_100[0];
  lVar2 = FUN_1400a2050();
  local_120 = &local_f0;
  local_128 = (undefined1 *)CONCAT44(local_128._4_4_,local_f8[0]);
  FUN_14005da08(lVar7 * 400 + 0x3a0 + lVar2,param_3,param_5,0);
  if (DAT_14040b498 < 56.3571) {
    DAT_14040b494 = DAT_14040b494 - DAT_14040b490;
  }
  local_104 = param_2[1];
  DAT_14040b494 = DAT_14040b494 - ((int)DAT_14040b490 + (int)DAT_14040b498);
  if (param_6 == 5) {
    local_108 = *param_3 * 0.5;
  }
  else {
    local_108 = *param_2 + 10.0;
  }
  puVar8 = local_d8;
  if (param_7 != -1) {
    DAT_14040b498 = DAT_14040b498 + 4.0;
    uVar3 = FUN_1400a20d8();
    uVar3 = FUN_140278860(uVar3,param_7);
    puVar8 = local_d8;
    local_e8 = local_108;
    local_e4 = local_104;
    local_128 = (undefined1 *)((ulonglong)local_128 & 0xffffffffffffff00);
    lVar4 = FUN_1401ea29c(uVar3,local_d8,&local_e8,0);
  }
  lVar7 = (longlong)local_100[0];
  lVar2 = FUN_1400a6e18();
  fVar10 = local_f0 + 10.0;
  fVar9 = (float)FUN_14005ef08(lVar7 * 400 + 0x3a0 + lVar2,local_f8[0]);
  if (*param_3 - fVar9 <= fVar10) {
    lVar7 = (longlong)local_100[0];
    lVar2 = FUN_1400a6e18();
    local_f0 = (float)FUN_14005ef08(lVar7 * 400 + 0x3a0 + lVar2,local_f8[0]);
    local_f0 = *param_3 - local_f0;
  }
  else {
    local_f0 = local_f0 + 10.0;
  }
  *param_3 = local_f0;
  param_3[1] = local_ec;
  local_d8 = &local_90;
  local_78 = 0xf;
  local_80 = 0;
  local_90 = 0;
  FUN_140004d38(&local_90,param_5,0,0xffffffffffffffff);
  local_98 = 0xf;
  local_a0 = 0;
  local_b0 = 0;
  FUN_140004e60(&local_b0,"label",5);
  local_e8 = local_f0;
  local_e4 = local_ec;
  local_d0 = local_108;
  local_cc = local_104;
  local_118 = 0;
  local_120 = (float *)CONCAT44(local_120._4_4_,0x3f800000);
  local_128 = &local_90;
  puVar5 = (undefined1 *)FUN_140021ebc(puVar8,&local_b0,&local_d0,&local_e8);
  local_d8 = puVar5;
  FUN_14002a7c4(puVar5,local_100[0],local_f8[0]);
  FUN_14002ac50(puVar5,param_6);
  if (lVar4 != 0) {
    lVar7 = (longlong)local_100[0];
    lVar2 = FUN_1400a6e18();
    local_cc = (float)FUN_14005ef08(lVar7 * 400 + 0x3a0 + lVar2,local_f8[0]);
    local_d0 = 1024.0;
    FUN_14002d574(lVar4,&local_d0,1,0);
    pfVar6 = (float *)FUN_14002f180(&local_e8,lVar4);
    local_108 = local_108 + *pfVar6;
    fVar9 = (float)FUN_1400910dc(0x41800000);
    local_108 = local_108 + fVar9;
    FUN_14002f3ec(puVar5,&local_108);
  }
  if ((param_8 != -1) && (param_8 != 4)) {
    pfVar6 = (float *)FUN_14002f180(&local_e8,puVar5);
    local_108 = local_108 + *pfVar6;
    local_cc = local_104;
    local_d0 = local_108;
    uVar3 = FUN_1401e3e50(param_8 + 0x65,puVar8,&local_d0,0);
    DAT_14040b494 = DAT_14040b494 + 1;
    lVar2 = (longlong)local_100[0];
    lVar4 = FUN_1400a6e18();
    local_cc = (float)FUN_14005ef08(lVar2 * 400 + 0x3a0 + lVar4,local_f8[0]);
    local_cc = local_cc * 0.5;
    local_d0 = 1024.0;
    FUN_14002d574(uVar3,&local_d0,1,0);
    pfVar6 = (float *)FUN_14002f318(&local_e8,uVar3);
    local_108 = *pfVar6;
    local_104 = pfVar6[1];
    pfVar6 = (float *)FUN_14002f180(&local_e8,uVar3);
    local_108 = local_108 - *pfVar6 * 0.5;
    pfVar6 = (float *)FUN_14002f180(&local_e8,uVar3);
    if (fVar1 < local_108 + *pfVar6) {
      pfVar6 = (float *)FUN_14002f180(&local_e8,uVar3);
      local_108 = fVar1 - *pfVar6;
    }
    FUN_14002f3ec(uVar3,&local_108);
    FUN_14029dd8c(*(longlong *)(puVar5 + 0x118) + 0x68,&local_d8);
    lVar4 = *(longlong *)(local_d8 + 0x118);
    lVar2 = *(longlong *)(lVar4 + 0x68);
    lVar7 = FUN_14001fea8(lVar4 + 0x68,lVar2,*(undefined8 *)(lVar2 + 8),&local_d8);
    if (*(longlong *)(lVar4 + 0x70) == 0xaaaaaaaaaaaaaa9) {
                    /* WARNING: Subroutine does not return */
      FUN_1402c6d54("list<T> too long");
    }
    *(longlong *)(lVar4 + 0x70) = *(longlong *)(lVar4 + 0x70) + 1;
    *(longlong *)(lVar2 + 8) = lVar7;
    **(longlong **)(lVar7 + 8) = lVar7;
    puVar5 = local_d8;
  }
  lVar4 = FUN_14002f180(&local_e8,puVar5);
  param_2[1] = *(float *)(lVar4 + 4) + param_2[1];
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
