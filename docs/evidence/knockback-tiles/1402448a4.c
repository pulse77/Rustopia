/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1402448a4(longlong param_1,undefined8 *param_2)

{
  undefined8 uVar1;
  undefined1 auStack_78 [32];
  undefined4 local_58;
  undefined4 local_54;
  undefined1 local_48 [16];
  undefined8 local_38;
  undefined8 local_30;
  undefined8 local_28;
  undefined1 *local_20;
  undefined8 *local_18;
  ulonglong local_10;
  
  local_28 = 0xfffffffffffffffe;
  local_10 = DAT_1403fff60 ^ (ulonglong)auStack_78;
  local_20 = local_48;
  local_30 = 0xf;
  local_38 = 0;
  local_48[0] = 0;
  local_18 = param_2;
  FUN_140004d38(local_48,param_2,0,0xffffffffffffffff);
  local_58 = *(undefined4 *)(param_1 + 8);
  local_54 = *(undefined4 *)(param_1 + 0xc);
  uVar1 = FUN_1400a6e70();
  FUN_1401a8bf8(uVar1,&local_58,local_48);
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
