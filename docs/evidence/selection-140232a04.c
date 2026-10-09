
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140232a04(undefined8 param_1,undefined8 *param_2)

{
  undefined8 uVar1;
  longlong lVar2;
  undefined1 auStack_88 [32];
  undefined8 local_68;
  undefined8 *local_60;
  undefined1 local_58;
  undefined7 uStack_57;
  undefined8 local_48;
  ulonglong local_40;
  undefined8 local_38 [3];
  ulonglong local_20;
  ulonglong local_18;

  local_68 = 0xfffffffffffffffe;
  local_18 = DAT_1403fff60 ^ (ulonglong)auStack_88;
  local_60 = param_2;
  uVar1 = FUN_14001fda8(local_38,"action|world_button\nname|",param_2);
  uVar1 = FUN_1400313b0(&local_58,uVar1,&DAT_14035eb5c);
  lVar2 = FUN_1400a6e18();
  FUN_14028503c(3,uVar1,*(undefined8 *)(*(longlong *)(lVar2 + 0x1010) + 0xe8));
  if (0xf < local_40) {
    FUN_140004184(CONCAT71(uStack_57,local_58),local_40 + 1,1);
  }
  local_40 = 0xf;
  local_48 = 0;
  local_58 = 0;
  if (0xf < local_20) {
    FUN_140004184(local_38[0],local_20 + 1,1);
  }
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
