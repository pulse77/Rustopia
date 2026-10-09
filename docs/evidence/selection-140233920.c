
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140233920(undefined8 param_1,undefined8 param_2,float *param_3,float *param_4,
                  float *param_5,undefined8 *param_6,undefined8 *param_7,float param_8,
                  undefined4 param_9)

{
  bool bVar1;
  int iVar2;
  longlong lVar3;
  undefined8 uVar4;
  float fVar5;
  float fVar6;
  float fVar7;
  float fVar8;
  undefined1 auStack_1e8 [32];
  undefined1 *local_1c8;
  float local_1c0;
  undefined4 local_1b8;
  undefined4 local_1a8;
  code *local_1a0;
  float local_198 [2];
  undefined1 *local_190;
  undefined8 local_188;
  undefined1 local_180 [32];
  undefined1 local_160 [32];
  undefined8 *local_140;
  undefined8 *local_138;
  undefined1 local_130;
  undefined7 uStack_12f;
  undefined8 local_120;
  ulonglong local_118;
  undefined1 local_110;
  undefined7 uStack_10f;
  undefined8 local_100;
  ulonglong local_f8;
  undefined1 local_f0;
  undefined7 uStack_ef;
  undefined8 local_e0;
  ulonglong local_d8;
  undefined1 local_d0 [56];
  ulonglong local_98;

  local_188 = 0xfffffffffffffffe;
  local_98 = DAT_1403fff60 ^ (ulonglong)auStack_1e8;
  local_140 = param_6;
  local_138 = param_7;
  local_1a8 = param_9;
  bVar1 = false;
  lVar3 = FUN_14001a980(param_6,&DAT_14035eb04,0,4);
  if (lVar3 != -1) {
    bVar1 = true;
    local_f8 = 0xf;
    local_100 = 0;
    local_110 = 0;
    FUN_140004e60(&local_110,&DAT_14035eab9,0);
    local_118 = 0xf;
    local_120 = 0;
    local_130 = 0;
    FUN_140004e60(&local_130,&DAT_14035eb0c,4);
    FUN_140092394(&local_130,&local_110,param_6);
    if (0xf < local_118) {
      FUN_140004184(CONCAT71(uStack_12f,local_130),local_118 + 1,1);
    }
    local_118 = 0xf;
    local_120 = 0;
    local_130 = 0;
    if (0xf < local_f8) {
      FUN_140004184(CONCAT71(uStack_10f,local_110),local_f8 + 1,1);
    }
    DAT_14040b6a4 = DAT_14040b6a4 - ((int)DAT_14040b6a0 + (int)DAT_14040b6a8);
  }
  fVar5 = (float)FUN_14002f8d4(1,0x3f800000,0x4139999a);
  iVar2 = FUN_14008fc58();
  if (iVar2 < 0x141) {
    DAT_14040b6a8 = DAT_14040b6a8 + 7.0;
    fVar5 = (float)FUN_14002f8d4(1,0x3f800000,0x4149999a);
  }
  if (DAT_14040b6d0 <= param_8) {
    DAT_14040b6d0 = param_8;
  }
  if (DAT_14040b6a8 < 106.127) {
    DAT_14040b6a4 = DAT_14040b6a4 - DAT_14040b6a0;
  }
  lVar3 = FUN_1400a2050();
  fVar6 = (float)FUN_14005ef08(lVar3 + 0x530,DAT_14040b6d0 * fVar5);
  fVar7 = fVar6 * 1.2 + 14.0;
  fVar5 = fVar5 * param_8;
  local_d8 = 0xf;
  local_e0 = 0;
  local_f0 = 0;
  FUN_140004d38(&local_f0,param_6,0,0xffffffffffffffff);
  lVar3 = FUN_1400a2050();
  FUN_14005d91c(lVar3 + 0x530,local_198,&local_f0,fVar5);
  DAT_14040b6a8 = DAT_14040b6a8 + 222759.0;
  fVar8 = fVar7 * 0.4 + 14.0;
  fVar6 = fVar8 + *param_3 + local_198[0];
  if (param_5[2] <= fVar6 && fVar6 != param_5[2]) {
    DAT_14040b6a4 = DAT_14040b6a4 - ((int)DAT_14040b6a0 + (int)DAT_14040b6a8);
    *param_3 = *param_5;
    DAT_14040b6a4 = DAT_14040b6a4 + 0x55;
    *param_4 = fVar7 + *param_4;
    DAT_14040b6a4 = DAT_14040b6a4 + 1;
    DAT_14040b6d0 = param_8;
    if (DAT_14040b6a8 < 87.0813) {
      DAT_14040b6a4 = DAT_14040b6a4 - DAT_14040b6a0;
    }
  }
  local_190 = &local_110;
  local_f8 = 0xf;
  local_100 = 0;
  local_110 = 0;
  FUN_140004d38(&local_110,&local_f0,0,0xffffffffffffffff);
  uVar4 = FUN_14001fda8(local_180,"button|",param_7);
  local_1c0 = (float)((uint)local_1c0 & 0xffffff00);
  local_1c8 = &local_110;
  lVar3 = FUN_140021288(param_2,uVar4,*param_3,*param_4);
  local_190 = (undefined1 *)lVar3;
  FUN_14002a7c4(lVar3,1,fVar5);
  local_1a0 = FUN_140232b2c;
  FUN_14003132c(local_d0,&local_1a0);
  local_118 = 0xf;
  local_120 = 0;
  local_130 = 0;
  FUN_140004e60(&local_130,"OnButtonSelected",0x10);
  uVar4 = FUN_14006a564(lVar3 + 0x88,&local_130);
  FUN_14003175c(uVar4,local_160,local_d0,0);
  FUN_140082dac(local_160);
  if (0xf < local_118) {
    FUN_140004184(CONCAT71(uStack_12f,local_130),local_118 + 1,1);
  }
  local_118 = 0xf;
  local_120 = 0;
  local_130 = 0;
  FUN_140012d98(local_d0);
  FUN_14002b8d0(lVar3,1000);
  local_1b8 = 1;
  local_1c8 = (undefined1 *)CONCAT71(local_1c8._1_7_,1);
  local_1c0 = fVar5;
  uVar4 = FUN_14021eea0(lVar3,local_1a8,local_1a8,0x41200000);
  local_118 = 0xf;
  local_120 = 0;
  local_130 = 0;
  FUN_140004e60(&local_130,"buttonbg|",9);
  FUN_14001da1c(uVar4,&local_130);
  local_1c0 = (float)FUN_1400068b8();
  local_1c8._0_4_ = 0x3f800000;
  FUN_140025f74(local_190,0,400,1);
  local_1c0 = (float)FUN_1400068b8();
  local_1c8 = (undefined1 *)CONCAT44(local_1c8._4_4_,0x3f800000);
  FUN_140025f74(uVar4,0,400,1);
  DAT_14040b6a4 = DAT_14040b6a4 + 0x36;
  *param_3 = local_198[0] + fVar8 + *param_3;
  if (DAT_14040b6a8 < 82.8847) {
    DAT_14040b6a4 = DAT_14040b6a4 - DAT_14040b6a0;
  }
  if (bVar1) {
    *param_3 = *param_5;
    DAT_14040b6a8 = DAT_14040b6a8 + 266521.0;
    *param_4 = fVar7 + *param_4;
    DAT_14040b6d0 = param_8;
  }
  if (0xf < local_d8) {
    FUN_140004184(CONCAT71(uStack_ef,local_f0),local_d8 + 1,1);
  }
  local_d8 = 0xf;
  local_e0 = 0;
  local_f0 = 0;
  if (0xf < (ulonglong)param_6[3]) {
    FUN_140004184(*param_6,param_6[3] + 1,1);
  }
  param_6[3] = 0xf;
  param_6[2] = 0;
  if (0xf < (ulonglong)param_6[3]) {
    param_6 = (undefined8 *)*param_6;
  }
  *(undefined1 *)param_6 = 0;
  if (0xf < (ulonglong)param_7[3]) {
    FUN_140004184(*param_7,param_7[3] + 1,1);
  }
  param_7[3] = 0xf;
  param_7[2] = 0;
  if (0xf < (ulonglong)param_7[3]) {
    param_7 = (undefined8 *)*param_7;
  }
  *(undefined1 *)param_7 = 0;
  return;
}
