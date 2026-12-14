/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1401ee728(undefined8 param_1,float *param_2,float *param_3,undefined8 *param_4,
                  undefined4 param_5)

{
  float fVar1;
  float fVar2;
  longlong lVar3;
  undefined8 uVar4;
  longlong lVar5;
  undefined1 auStack_148 [32];
  undefined1 *local_128;
  float *local_120;
  undefined4 local_118;
  undefined4 local_108;
  int local_104;
  float local_100;
  float local_fc;
  undefined1 local_f8 [8];
  float local_f0;
  float local_ec;
  float local_e0;
  float local_dc;
  undefined8 local_d0;
  undefined1 *local_c8;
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
  
  local_d0 = 0xfffffffffffffffe;
  local_78 = DAT_1403fff60 ^ (ulonglong)auStack_148;
  fVar1 = *param_2;
  fVar2 = param_2[1];
  param_2[1] = fVar2 + 5.0;
  local_80 = 0xf;
  local_88 = 0;
  local_98 = 0;
  local_c0 = param_4;
  FUN_140004e60(&local_98,&DAT_1403536ec,1);
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8 = 0;
  FUN_140004e60(&local_b8,&DAT_1403541ac,4);
  FUN_140092394(&local_b8,&local_98,param_4);
  if (0xf < local_a0) {
    FUN_140004184(CONCAT71(uStack_b7,local_b8),local_a0 + 1,1);
  }
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8 = 0;
  if (0xf < local_80) {
    FUN_140004184(CONCAT71(uStack_97,local_98),local_80 + 1,1);
  }
  local_104 = 0;
  FUN_1401e36cc(&local_104,&local_108);
  local_100 = 0.0;
  local_fc = 0.0;
  lVar5 = (longlong)local_104;
  lVar3 = FUN_1400a2050();
  local_120 = &local_100;
  local_128 = (undefined1 *)CONCAT44(local_128._4_4_,local_108);
  FUN_14005da08(lVar5 * 400 + 0x3a0 + lVar3,param_3,param_4,0);
  DAT_14040b494 = DAT_14040b494 + 1;
  local_100 = local_100 + 10.0;
  if (*param_3 <= local_100) {
    local_100 = *param_3;
  }
  *param_3 = local_100;
  param_3[1] = local_fc;
  local_c8 = &local_98;
  local_80 = 0xf;
  local_88 = 0;
  local_98 = 0;
  FUN_140004d38(&local_98,param_4,0,0xffffffffffffffff);
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8 = 0;
  FUN_140004e60(&local_b8,"textbox",7);
  local_f0 = *param_3;
  local_ec = param_3[1];
  local_118 = param_5;
  local_120 = (float *)CONCAT44(local_120._4_4_,local_108);
  local_128 = &local_98;
  local_e0 = fVar1 + 10.0;
  local_dc = fVar2;
  uVar4 = FUN_140021ebc(param_1,&local_b8,&local_e0,&local_f0);
  FUN_14002a7c4(uVar4,local_104,local_108);
  lVar3 = FUN_14002f180(local_f8,uVar4);
  param_2[1] = *(float *)(lVar3 + 4) + param_2[1];
  if (0xf < (ulonglong)param_4[3]) {
    FUN_140004184(*param_4,param_4[3] + 1,1);
  }
  param_4[3] = 0xf;
  param_4[2] = 0;
  if (0xf < (ulonglong)param_4[3]) {
    param_4 = (undefined8 *)*param_4;
  }
  *(undefined1 *)param_4 = 0;
  return;
}
