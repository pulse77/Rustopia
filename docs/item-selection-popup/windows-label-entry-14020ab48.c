/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14020ab48(float *param_1,undefined8 *param_2)

{
  undefined4 uVar1;
  longlong lVar2;
  undefined8 uVar3;
  longlong lVar4;
  float fVar5;
  float fVar6;
  float fVar7;
  float fVar8;
  undefined1 auStack_118 [32];
  undefined1 *local_f8;
  undefined4 local_f0;
  float local_e8;
  float local_e4;
  undefined4 local_e0;
  int local_dc;
  undefined8 local_d8;
  undefined8 local_c8;
  undefined1 local_b8 [16];
  undefined8 local_a8;
  undefined8 local_a0;
  undefined1 local_98 [16];
  undefined8 local_88;
  undefined8 local_80;
  undefined8 local_78;
  undefined8 *local_70;
  undefined1 local_68;
  undefined7 uStack_67;
  undefined8 local_58;
  ulonglong local_50;
  ulonglong local_48;

  local_78 = 0xfffffffffffffffe;
  local_48 = DAT_1403fff60 ^ (ulonglong)auStack_118;
  DAT_14040b5d4 = DAT_14040b5d4 - ((int)DAT_14040b5d0 + (int)DAT_14040b5d8);
  local_70 = param_2;
  FUN_1400302f0(&local_dc,&local_e0,0x41c00000);
  lVar4 = (longlong)local_dc;
  lVar2 = FUN_1400a6e18();
  FUN_14005d91c(lVar4 * 400 + 0x3a0 + lVar2,&local_e8,param_2,local_e0);
  DAT_14040b5d4 = DAT_14040b5d4 + 1;
  fVar5 = (float)FUN_1400910b0(0x41f00000);
  fVar8 = param_1[1] - (fVar5 + local_e4);
  fVar7 = *param_1 - local_e8 * 0.5;
  fVar6 = (float)FUN_14008fc8c();
  fVar5 = 0.0;
  if (0.0 <= fVar7) {
    fVar5 = fVar7;
  }
  fVar7 = fVar6 - local_e8;
  if (fVar5 <= fVar6 - local_e8) {
    fVar7 = fVar5;
  }
  local_d8 = local_b8;
  local_c8 = local_98;
  local_50 = 0xf;
  local_58 = 0;
  local_68 = 0;
  FUN_140004e60(&local_68,&DAT_140358624,3);
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8[0] = 0;
  FUN_140004d38(local_b8,param_2,0,0xffffffffffffffff);
  local_80 = 0xf;
  local_88 = 0;
  local_98[0] = 0;
  FUN_140004e60(local_98,"label",5);
  uVar3 = FUN_140008a50();
  uVar3 = FUN_14001dc6c(uVar3,&local_68);
  local_f8 = local_b8;
  lVar2 = FUN_140020ff8(uVar3,local_98,fVar7,fVar8);
  if (0xf < local_50) {
    FUN_140004184(CONCAT71(uStack_67,local_68),local_50 + 1,1);
  }
  local_50 = 0xf;
  local_58 = 0;
  local_68 = 0;
  FUN_14002a7c4(lVar2,local_dc,local_e0);
  FUN_1400300c8(lVar2,0xb4);
  local_f0 = FUN_1400068b8();
  local_f8._0_4_ = 0x3f800000;
  FUN_140025f74(lVar2,1,300,0);
  DAT_14040b5d4 = DAT_14040b5d4 + 0x5b;
  local_f8._0_4_ = FUN_1400068b8();
  FUN_140025ea8(lVar2,0,500,2000);
  fVar5 = (float)FUN_1400910dc(0x41200000);
  local_e8 = local_e8 + fVar5 * 2.0;
  local_e4 = local_e4 + fVar5 * 2.0;
  local_c8 = (undefined1 *)CONCAT44(local_e4,local_e8);
  local_d8 = (undefined1 *)CONCAT44(fVar8 - fVar5,fVar7 - fVar5);
  local_f8._0_4_ = 0;
  uVar3 = FUN_140021bc4(*(undefined8 *)(lVar2 + 0x118),&local_d8,&local_c8,0xb4);
  FUN_14001e064(*(undefined8 *)(lVar2 + 0x118),lVar2);
  local_f0 = FUN_1400068b8();
  local_f8._0_4_ = 0x3f800000;
  FUN_140025f74(uVar3,1,300,0);
  uVar1 = FUN_1400068b8();
  local_f8 = (undefined1 *)CONCAT44(local_f8._4_4_,uVar1);
  FUN_140025ea8(uVar3,0,500,2000);
  if (0xf < (ulonglong)param_2[3]) {
    FUN_140004184(*param_2,param_2[3] + 1,1);
  }
  param_2[3] = 0xf;
  param_2[2] = 0;
  if (0xf < (ulonglong)param_2[3]) {
    param_2 = (undefined8 *)*param_2;
  }
  *(undefined1 *)param_2 = 0;
  return;
}
