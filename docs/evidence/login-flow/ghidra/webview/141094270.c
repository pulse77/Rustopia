
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_141094270(undefined8 param_1,longlong *param_2,undefined8 param_3)

{
  longlong *plVar1;
  longlong lVar2;
  undefined1 auStack_c8 [32];
  longlong *plStack_a8;
  undefined8 uStack_a0;
  uint uStack_98;
  undefined4 uStack_94;
  undefined4 uStack_90;
  undefined4 uStack_8c;
  undefined8 uStack_88;
  undefined8 uStack_80;
  uint uStack_78;
  undefined4 uStack_74;
  undefined4 uStack_70;
  undefined4 uStack_6c;
  undefined8 uStack_68;
  undefined8 uStack_60;
  undefined *puStack_58;
  undefined8 uStack_50;
  uint uStack_48;
  undefined4 uStack_44;
  undefined4 uStack_40;
  undefined4 uStack_3c;
  undefined4 uStack_38;
  undefined4 uStack_34;
  undefined4 uStack_30;
  undefined4 uStack_2c;
  undefined **ppuStack_20;
  ulonglong uStack_18;
  
  uStack_18 = DAT_142221bc0 ^ (ulonglong)auStack_c8;
  plVar1 = param_2 + 2;
  if (0xf < (ulonglong)param_2[3]) {
    param_2 = (longlong *)*param_2;
  }
  if (*plVar1 == 0xc) {
    lVar2 = *param_2 + -0x695365766974616e;
    if (lVar2 == 0) {
      lVar2 = (ulonglong)*(uint *)(param_2 + 1) - 0x6e496e67;
    }
    if (lVar2 == 0) {
      FUN_1411a6b40(&plStack_a8);
      FUN_140614a80(&uStack_78,param_3);
      uStack_48 = uStack_78;
      uStack_94 = uStack_74;
      uStack_90 = uStack_70;
      uStack_8c = uStack_6c;
      uStack_38 = (undefined4)uStack_68;
      uStack_34 = uStack_68._4_4_;
      uStack_30 = (undefined4)uStack_60;
      uStack_2c = uStack_60._4_4_;
      uStack_68 = 0;
      uStack_60 = 0xf;
      uStack_78 = uStack_78 & 0xffffff00;
      puStack_58 = &UNK_141d6a450;
      uStack_44 = uStack_74;
      uStack_40 = uStack_70;
      uStack_3c = uStack_6c;
      uStack_88 = 0;
      uStack_80 = 0xf;
      uStack_98 = uStack_48 & 0xffffff00;
      ppuStack_20 = &puStack_58;
      uStack_a0 = param_1;
      uStack_50 = param_1;
      (**(code **)(*plStack_a8 + 0x10))(plStack_a8,&puStack_58);
      if (ppuStack_20 != (undefined **)0x0) {
        (**(code **)(*ppuStack_20 + 0x20))(ppuStack_20,ppuStack_20 != &puStack_58);
      }
      if (plStack_a8 != (longlong *)0x0) {
        (**(code **)*plStack_a8)(plStack_a8,1);
      }
    }
  }
  return;
}

