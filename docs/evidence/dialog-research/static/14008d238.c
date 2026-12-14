/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 * FUN_14008d238(undefined8 *param_1,longlong param_2,undefined8 *param_3)

{
  ulonglong uVar1;
  undefined8 uVar2;
  undefined8 *puVar3;
  longlong lVar4;
  longlong lVar5;
  undefined1 auStack_88 [32];
  undefined4 local_68;
  undefined8 local_60;
  undefined8 *local_58;
  undefined8 local_50 [3];
  ulonglong local_38;
  ulonglong local_30;
  
  local_60 = 0xfffffffffffffffe;
  local_30 = DAT_1403fff60 ^ (ulonglong)auStack_88;
  lVar4 = 0;
  *param_1 = 0;
  param_1[1] = 0;
  param_1[2] = 0;
  local_68 = 1;
  local_58 = param_1;
  if (*(longlong *)(param_2 + 0x10) != 0) {
    do {
      puVar3 = param_3;
      if (0xf < (ulonglong)param_3[3]) {
        puVar3 = (undefined8 *)*param_3;
      }
      uVar1 = FUN_14001a980(param_2,puVar3,lVar4,param_3[2]);
      lVar5 = uVar1 - lVar4;
      if (uVar1 == 0xffffffffffffffff) {
        lVar5 = -1;
      }
      uVar2 = FUN_1400319d0(param_2,local_50,lVar4,lVar5);
      FUN_14005844c(param_1,uVar2);
      if (0xf < local_38) {
        FUN_140004184(local_50[0],local_38 + 1,1);
      }
      lVar4 = -1;
      if (uVar1 <= (ulonglong)~param_3[2]) {
        lVar4 = param_3[2] + uVar1;
      }
    } while (uVar1 != 0xffffffffffffffff);
  }
  return param_1;
}
