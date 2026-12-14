
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1401af2fc(undefined8 param_1,undefined4 param_2,undefined4 *param_3,undefined4 param_4,
                  undefined4 param_5,undefined4 param_6)

{
  undefined8 uVar1;
  undefined1 auStackY_248 [32];
  undefined1 local_210;
  undefined7 uStack_20f;
  undefined8 local_200;
  ulonglong local_1f8;
  undefined4 local_1e8 [4];
  undefined4 local_1d8;
  longlong local_1a8;
  undefined4 local_1a0 [4];
  undefined4 local_190;
  undefined4 local_18c;
  longlong local_160;
  undefined4 local_158 [4];
  undefined4 local_148;
  longlong local_118;
  undefined4 local_110 [4];
  undefined4 local_100;
  longlong local_d0;
  ulonglong local_38;

  local_38 = DAT_1403fff60 ^ (ulonglong)auStackY_248;
  _eh_vector_constructor_iterator_
            (local_1e8,0x48,6,(_func_void_void_ptr *)&LAB_14000a508,FUN_1400983f0);
  local_1e8[0] = 5;
  local_1d8 = param_2;
  if (local_1a8 != 0) {
    FUN_14000b018(local_1a8,local_1e8);
  }
  local_1a0[0] = 3;
  local_190 = *param_3;
  local_18c = param_3[1];
  if (local_160 != 0) {
    FUN_14000b018(local_160,local_1a0);
  }
  local_158[0] = 1;
  local_148 = param_4;
  if (local_118 != 0) {
    FUN_14000b018(local_118,local_158);
  }
  local_110[0] = 1;
  local_100 = param_5;
  if (local_d0 != 0) {
    FUN_14000b018(local_d0,local_110);
  }
  DAT_14040b380 = DAT_14040b380 + 5.0;
  local_1f8 = 0xf;
  local_200 = 0;
  local_210 = 0;
  FUN_140004e60(&local_210,"OnParticleEffect",0x10);
  FUN_1400068b8();
  uVar1 = FUN_1400a2098();
  FUN_140067acc(uVar1,param_1,param_6,&local_210);
  if (0xf < local_1f8) {
    FUN_140004184(CONCAT71(uStack_20f,local_210),local_1f8 + 1,1);
  }
  _eh_vector_destructor_iterator_(local_1e8,0x48,6,FUN_1400983f0);
  return;
}
