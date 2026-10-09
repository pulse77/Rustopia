
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Removing unreachable block (ram,0x00014008c199) */
/* WARNING: Removing unreachable block (ram,0x00014008c1e1) */

undefined4 FUN_14008c0e4(undefined8 *param_1)

{
  undefined4 uVar1;
  undefined8 uVar2;
  longlong lVar3;
  undefined1 auStack_88 [32];
  undefined1 local_68;
  undefined4 local_58 [2];
  undefined1 local_50 [16];
  undefined8 local_40;
  undefined8 local_38;
  undefined8 local_30;
  undefined1 *local_28;
  undefined8 *local_20;
  ulonglong local_18;

  local_30 = 0xfffffffffffffffe;
  local_18 = DAT_1403fff60 ^ (ulonglong)auStack_88;
  local_28 = local_50;
  local_38 = 0xf;
  local_40 = 0;
  local_50[0] = 0;
  local_20 = param_1;
  FUN_140004d38(local_50,param_1,0,0xffffffffffffffff);
  uVar2 = FUN_1400a20a8();
  local_68 = 0;
  lVar3 = FUN_140055f30(uVar2,local_50,local_58,0);
  if (lVar3 == 0) {
    if (0xf < (ulonglong)param_1[3]) {
      FUN_140004184(*param_1,param_1[3] + 1,1);
    }
    param_1[3] = 0xf;
    param_1[2] = 0;
    uVar1 = 0;
  }
  else {
    uVar1 = FUN_14008c084(lVar3,local_58[0]);
    FUN_1402c8cd4(lVar3);
    if (0xf < (ulonglong)param_1[3]) {
      FUN_140004184(*param_1,param_1[3] + 1,1);
    }
    param_1[3] = 0xf;
    param_1[2] = 0;
  }
  *(undefined1 *)param_1 = 0;
  return uVar1;
}
