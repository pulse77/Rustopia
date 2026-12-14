
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Removing unreachable block (ram,0x0001401f276a) */
/* WARNING: Removing unreachable block (ram,0x0001401f2799) */

longlong FUN_1401f2570(undefined8 param_1,float *param_2,undefined8 param_3,undefined8 *param_4,
                      undefined8 *param_5,undefined1 param_6,char param_7)

{
  float fVar1;
  float fVar2;
  undefined8 uVar3;
  longlong lVar4;
  longlong lVar5;
  undefined1 auStack_198 [32];
  float local_178;
  undefined1 local_170;
  undefined4 local_168;
  undefined4 local_160;
  char local_158;
  code *local_148;
  undefined1 local_140 [8];
  undefined1 local_138 [16];
  undefined8 local_128;
  undefined8 local_120;
  undefined8 local_118;
  undefined1 local_110 [32];
  undefined1 local_f0 [32];
  undefined8 *local_d0;
  undefined8 *local_c8;
  undefined1 local_c0;
  undefined7 uStack_bf;
  undefined8 local_b0;
  ulonglong local_a8;
  undefined1 local_a0 [56];
  ulonglong local_68;
  
  local_118 = 0xfffffffffffffffe;
  local_68 = DAT_1403fff60 ^ (ulonglong)auStack_198;
  local_c8 = param_5;
  fVar1 = param_2[1];
  param_2[1] = fVar1 + 5.0;
  fVar2 = *param_2;
  local_148 = (code *)local_138;
  local_120 = 0xf;
  local_128 = 0;
  local_138[0] = (code)0x0;
  local_d0 = param_4;
  FUN_140004d38(local_138,param_5,0,0xffffffffffffffff);
  uVar3 = FUN_14001fda8(local_110,"input_checkbox|",param_4);
  local_158 = param_7;
  local_160 = 0x3f800000;
  local_168 = 0;
  local_170 = param_6;
  local_178 = fVar1 + 5.0;
  lVar4 = FUN_140022b38(param_1,uVar3,local_138,fVar2 + 10.0);
  if (param_7 == '\0') {
    local_148 = FUN_1401e8c00;
    FUN_14003132c(local_a0,&local_148);
    local_a8 = 0xf;
    local_b0 = 0;
    local_c0 = 0;
    FUN_140004e60(&local_c0,"OnButtonSelected",0x10);
    uVar3 = FUN_14006a564(lVar4 + 0x88,&local_c0);
    FUN_14003175c(uVar3,local_f0,local_a0,0);
    FUN_140082dac(local_f0);
    if (0xf < local_a8) {
      FUN_140004184(CONCAT71(uStack_bf,local_c0),local_a8 + 1,1);
    }
    local_a8 = 0xf;
    local_b0 = 0;
    local_c0 = 0;
    FUN_140012d98(local_a0);
  }
  lVar5 = FUN_14002f180(local_140,lVar4);
  param_2[1] = *(float *)(lVar5 + 4) + param_2[1] + 5.0;
  if (0xf < (ulonglong)param_4[3]) {
    FUN_140004184(*param_4,param_4[3] + 1,1);
  }
  param_4[3] = 0xf;
  param_4[2] = 0;
  *(undefined1 *)param_4 = 0;
  if (0xf < (ulonglong)param_5[3]) {
    FUN_140004184(*param_5,param_5[3] + 1,1);
  }
  param_5[3] = 0xf;
  param_5[2] = 0;
  *(undefined1 *)param_5 = 0;
  return lVar4;
}


