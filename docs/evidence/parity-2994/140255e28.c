
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8
FUN_140255e28(longlong param_1,undefined8 *param_2,undefined4 param_3,undefined4 param_4,
             longlong *param_5,undefined4 param_6,undefined1 param_7)

{
  undefined8 uVar1;
  longlong lVar2;
  ulonglong uVar3;
  undefined1 auStack_a8 [32];
  undefined4 local_88;
  undefined4 local_80;
  undefined1 local_78;
  undefined8 local_68;
  undefined8 *local_60;
  ulonglong local_58;
  
  local_68 = 0xfffffffffffffffe;
  local_58 = DAT_1403fff60 ^ (ulonglong)auStack_a8;
  local_60 = param_2;
  if (*(char *)(param_1 + 0x130) == '\0') {
    uVar3 = param_2[3];
  }
  else {
    uVar1 = FUN_1400a6e70();
    uVar1 = FUN_1401a89d8(uVar1);
    local_78 = param_7;
    local_80 = param_6;
    local_88 = *(undefined4 *)(param_1 + 0x14);
    lVar2 = FUN_14029fb48(uVar1,param_3,param_4,*(undefined4 *)(param_1 + 0x10));
    if (lVar2 != 0) {
      DAT_14040b93c = DAT_14040b93c + 182528.0;
      *param_5 = lVar2;
      if (0xf < (ulonglong)param_2[3]) {
        FUN_140004184(*param_2,param_2[3] + 1,1);
      }
      param_2[3] = 0xf;
      param_2[2] = 0;
      if (0xf < (ulonglong)param_2[3]) {
        param_2 = (undefined8 *)*param_2;
      }
      uVar1 = 1;
      goto LAB_140255f50;
    }
    uVar3 = param_2[3];
  }
  if (0xf < uVar3) {
    FUN_140004184(*param_2,uVar3 + 1,1);
  }
  param_2[3] = 0xf;
  param_2[2] = 0;
  if (0xf < (ulonglong)param_2[3]) {
    param_2 = (undefined8 *)*param_2;
  }
  uVar1 = 0;
LAB_140255f50:
  *(undefined1 *)param_2 = 0;
  return uVar1;
}

