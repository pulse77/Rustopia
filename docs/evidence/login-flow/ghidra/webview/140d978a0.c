
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8
FUN_140d978a0(longlong param_1,longlong param_2,undefined8 param_3,undefined4 param_4,
             undefined8 param_5)

{
  undefined8 uVar1;
  undefined8 ****ppppuVar2;
  undefined1 auStack_c8 [32];
  undefined8 uStack_a8;
  longlong lStack_90;
  longlong alStack_80 [4];
  undefined4 auStack_60 [2];
  undefined8 ***apppuStack_58 [3];
  ulonglong uStack_40;
  char cStack_38;
  ulonglong uStack_30;
  
  uStack_30 = DAT_142221bc0 ^ (ulonglong)auStack_c8;
  if (*(char *)(param_1 + 8) == '\0') {
    lStack_90 = param_1;
    FUN_140d96e90(param_1,param_5);
    if (*(longlong *)(param_2 + 0x10) == 0) {
      alStack_80[2] = 0xb;
      alStack_80[3] = 0xf;
      alStack_80[0] = 0x6c623a74756f6261;
      alStack_80[1] = 0x6b6e61;
      (**(code **)(*DAT_1423ff9f0 + 8))(DAT_1423ff9f0,auStack_60,alStack_80);
      if (0xf < (ulonglong)alStack_80[3]) {
        if (0xfff < alStack_80[3] + 1U) {
          if (0x1f < (alStack_80[0] - *(longlong *)(alStack_80[0] + -8)) - 8U) {
            uStack_a8 = 0;
                    /* WARNING: Subroutine does not return */
            FUN_141770bb8(0,0,0,0);
          }
        }
        thunk_FUN_1417db760();
      }
    }
    else {
      uStack_a8 = CONCAT44(uStack_a8._4_4_,param_4);
      (**(code **)(*DAT_1423ff9f0 + 0x10))(DAT_1423ff9f0,auStack_60,param_2,param_3);
    }
    if (cStack_38 == '\0') {
      *(undefined1 *)(param_1 + 8) = 1;
      uVar1 = 1;
    }
    else {
      if (*(longlong *)(param_1 + 0x10) != 0) {
        ppppuVar2 = apppuStack_58;
        if (0xf < uStack_40) {
          ppppuVar2 = (undefined8 ****)apppuStack_58[0];
        }
        FUN_1411a6480(&UNK_141d57c20,auStack_60[0],ppppuVar2);
        (**(code **)(**(longlong **)(param_1 + 0x10) + 8))(*(longlong **)(param_1 + 0x10),999);
      }
      if (cStack_38 != '\0') {
        FUN_14063c130(apppuStack_58);
      }
      uVar1 = 0;
    }
  }
  else {
    uVar1 = 0;
  }
  return uVar1;
}

