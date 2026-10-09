
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Removing unreachable block (ram,0x0001400a5b37) */

undefined8 FUN_1400a5a88(longlong param_1,undefined8 param_2,undefined8 *param_3)

{
  undefined8 uVar1;
  undefined1 auStack_78 [32];
  undefined4 local_58;
  undefined8 local_50;
  undefined8 *local_48;
  undefined1 local_40;
  undefined7 uStack_3f;
  undefined8 local_30;
  ulonglong local_28;
  ulonglong local_20;

  local_50 = 0xfffffffffffffffe;
  local_20 = DAT_1403fff60 ^ (ulonglong)auStack_78;
  local_58 = 0;
  local_48 = param_3;
  uVar1 = FUN_1400936a0(&local_40,param_3);
  FUN_14003140c(param_2,param_1 + 0x1300,uVar1);
  if (0xf < local_28) {
    FUN_140004184(CONCAT71(uStack_3f,local_40),local_28 + 1,1);
  }
  local_28 = 0xf;
  local_30 = 0;
  local_40 = 0;
  if (0xf < (ulonglong)param_3[3]) {
    FUN_140004184(*param_3,param_3[3] + 1,1);
  }
  param_3[3] = 0xf;
  param_3[2] = 0;
  *(undefined1 *)param_3 = 0;
  return param_2;
}
