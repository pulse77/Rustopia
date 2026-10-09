
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_140232808(undefined8 *param_1,undefined4 param_2)

{
  undefined4 uVar1;
  undefined8 uVar2;
  undefined1 auStack_68 [32];
  undefined1 local_48 [16];
  undefined8 local_38;
  undefined8 local_30;
  undefined8 local_28;
  undefined8 *local_18;
  ulonglong local_10;

  local_28 = 0xfffffffffffffffe;
  local_10 = DAT_1403fff60 ^ (ulonglong)auStack_68;
  DAT_14040b6a1 = 0;
  local_18 = param_1;
  uVar2 = FUN_1400a2050();
  uVar1 = FUN_1400077e8(uVar2);
  _DAT_14040b6ac = FUN_140008a88(uVar1);
  if (param_1 != &DAT_1403feb70) {
    FUN_140004d38(&DAT_1403feb70,param_1,0,0xffffffffffffffff);
  }
  local_30 = 0xf;
  local_38 = 0;
  local_48[0] = 0;
  FUN_140004d38(local_48,param_1,0,0xffffffffffffffff);
  FUN_140231bec(local_48,param_2,0);
  if (0xf < (ulonglong)param_1[3]) {
    FUN_140004184(*param_1,param_1[3] + 1,1);
  }
  param_1[3] = 0xf;
  param_1[2] = 0;
  if (0xf < (ulonglong)param_1[3]) {
    param_1 = (undefined8 *)*param_1;
  }
  *(undefined1 *)param_1 = 0;
  return;
}
