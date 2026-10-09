
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Removing unreachable block (ram,0x0001402329d8) */

void FUN_1402328fc(longlong param_1,undefined8 *param_2)

{
  undefined1 auStack_78 [32];
  undefined8 local_58;
  undefined8 *local_48;
  undefined1 local_40;
  undefined7 uStack_3f;
  undefined8 local_30;
  ulonglong local_28;
  ulonglong local_20;

  local_58 = 0xfffffffffffffffe;
  local_20 = DAT_1403fff60 ^ (ulonglong)auStack_78;
  DAT_14040b6a4 = DAT_14040b6a4 + 1;
  local_28 = 0xf;
  local_30 = 0;
  local_40 = 0;
  local_48 = param_2;
  FUN_140004d38(&local_40,param_2,0,0xffffffffffffffff);
  FUN_140231974(&local_40);
  local_28 = 0xf;
  local_30 = 0;
  local_40 = 0;
  FUN_140004e60(&local_40,"Start",5);
  FUN_14002438c(&local_40,*(undefined8 *)(param_1 + 0x118));
  if (0xf < local_28) {
    FUN_140004184(CONCAT71(uStack_3f,local_40),local_28 + 1,1);
  }
  if (0xf < (ulonglong)param_2[3]) {
    FUN_140004184(*param_2,param_2[3] + 1,1);
  }
  param_2[3] = 0xf;
  param_2[2] = 0;
  *(undefined1 *)param_2 = 0;
  return;
}
