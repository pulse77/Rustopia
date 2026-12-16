
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14107e420(longlong param_1)

{
  longlong lVar1;
  char cVar2;
  longlong lVar3;
  undefined8 ****ppppuVar4;
  undefined1 *puVar5;
  undefined1 auStack_188 [32];
  undefined8 uStack_168;
  undefined1 uStack_160;
  undefined1 auStack_158 [8];
  undefined *puStack_150;
  undefined *puStack_148;
  undefined8 ***pppuStack_140;
  undefined *puStack_138;
  undefined8 ***pppuStack_130;
  undefined8 ***pppuStack_128;
  undefined8 uStack_120;
  undefined8 uStack_118;
  ulonglong uStack_110;
  undefined8 ***pppuStack_108;
  undefined8 uStack_100;
  undefined8 uStack_f8;
  ulonglong uStack_f0;
  undefined1 uStack_e8;
  undefined7 uStack_e7;
  ulonglong uStack_d8;
  ulonglong uStack_d0;
  undefined1 uStack_c8;
  undefined7 uStack_c7;
  ulonglong uStack_b8;
  ulonglong uStack_b0;
  undefined8 ***apppuStack_a8 [2];
  undefined4 uStack_98;
  ulonglong uStack_90;
  undefined8 ***pppuStack_88;
  undefined8 uStack_80;
  undefined8 ***pppuStack_78;
  undefined8 uStack_70;
  longlong lStack_68;
  undefined8 uStack_60;
  undefined *puStack_58;
  undefined *puStack_50;
  undefined1 uStack_48;
  undefined7 uStack_47;
  undefined8 uStack_38;
  ulonglong uStack_30;
  ulonglong uStack_28;
  
  uStack_28 = DAT_142221bc0 ^ (ulonglong)auStack_188;
  FUN_1411a6480(&DAT_141d68400);
  puStack_150 = &DAT_141d67e28;
  FUN_140dc0aa0(&puStack_150,apppuStack_a8);
  uStack_100 = 0;
  uStack_f8 = 0;
  uStack_f0 = 0xf;
  pppuStack_108 = (undefined8 ****)0x0;
  ppppuVar4 = apppuStack_a8;
  if (0xf < uStack_90) {
    ppppuVar4 = (undefined8 ****)apppuStack_a8[0];
  }
  FUN_14124e180(auStack_158,ppppuVar4,uStack_98,&pppuStack_108);
  FUN_140614a80(&uStack_c8,*(longlong *)(param_1 + 0x3a0) + 0x548);
  uStack_120 = 0;
  uStack_118 = 0;
  uStack_110 = 0xf;
  pppuStack_128 = (undefined8 ****)0x0;
  puVar5 = &uStack_c8;
  if (0xf < uStack_b0) {
    puVar5 = (undefined1 *)CONCAT71(uStack_c7,uStack_c8);
  }
  FUN_14124e180(auStack_158,puVar5,uStack_b8 & 0xffffffff,&pppuStack_128);
  pppuStack_88 = &pppuStack_128;
  if (0xf < uStack_110) {
    pppuStack_88 = pppuStack_128;
  }
  pppuStack_78 = &pppuStack_108;
  if (0xf < uStack_f0) {
    pppuStack_78 = pppuStack_108;
  }
  uStack_80 = uStack_118;
  uStack_70 = uStack_f8;
  puStack_148 = (undefined *)0xdd;
  puStack_138 = &DAT_141d68410;
  pppuStack_130 = (undefined8 ***)0x1d;
  pppuStack_140 = &pppuStack_88;
  FUN_14128e690(&uStack_e8,&puStack_138,&puStack_148);
  lVar3 = *(longlong *)(param_1 + 0x3a0);
  pppuStack_88 = (undefined8 ***)(param_1 + 0x3c0);
  if (0xf < *(ulonglong *)(param_1 + 0x3d8)) {
    pppuStack_88 = *(undefined8 ****)(param_1 + 0x3c0);
  }
  uStack_80 = *(undefined8 *)(param_1 + 0x3d0);
  pppuStack_78 = (undefined8 ***)(lVar3 + 0x568);
  if (0xf < *(ulonglong *)(lVar3 + 0x580)) {
    pppuStack_78 = *(undefined8 ****)(lVar3 + 0x568);
  }
  uStack_70 = *(undefined8 *)(lVar3 + 0x578);
  lStack_68 = param_1 + 0x438;
  if (0xf < *(ulonglong *)(param_1 + 0x450)) {
    lStack_68 = *(longlong *)(param_1 + 0x438);
  }
  uStack_60 = *(undefined8 *)(param_1 + 0x448);
  puStack_58 = &DAT_141d683a8;
  puStack_50 = puStack_150;
  puStack_138 = (undefined *)0xcddd;
  puStack_148 = &DAT_141d68430;
  pppuStack_140 = (undefined8 ***)0x14;
  pppuStack_130 = &pppuStack_88;
  FUN_14128e690(&uStack_48,&puStack_148,&puStack_138);
  lVar3 = _DAT_142215150;
  lVar1 = DAT_14242a870;
  if ((DAT_14242a870 == 0) &&
     (puStack_148 = (undefined *)FUN_14175de24(0x18), lVar3 = 0, lVar1 = 0,
     puStack_148 != (undefined *)0x0)) {
    lVar3 = FUN_140d92ee0(puStack_148);
    lVar1 = lVar3;
  }
  DAT_14242a870 = lVar1;
  _DAT_142215150 = lVar3;
  uStack_168 = *(undefined8 *)(param_1 + 1000);
  puVar5 = &uStack_e8;
  if (0xf < uStack_d0) {
    puVar5 = (undefined1 *)CONCAT71(uStack_e7,uStack_e8);
  }
  uStack_160 = 1;
  cVar2 = FUN_140d93950(DAT_14242a870,&uStack_48,puVar5,uStack_d8 & 0xffffffff);
  if (cVar2 != '\0') {
    FUN_14107d790(param_1);
  }
  if (0xf < uStack_30) {
    if ((0xfff < uStack_30 + 1) &&
       (0x1f < (CONCAT71(uStack_47,uStack_48) - *(longlong *)(CONCAT71(uStack_47,uStack_48) + -8)) -
               8U)) {
      uStack_168 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  uStack_38 = 0;
  uStack_30 = 0xf;
  uStack_48 = 0;
  if (0xf < uStack_d0) {
    if ((0xfff < uStack_d0 + 1) &&
       (0x1f < (CONCAT71(uStack_e7,uStack_e8) - *(longlong *)(CONCAT71(uStack_e7,uStack_e8) + -8)) -
               8U)) {
      uStack_168 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  uStack_d8 = 0;
  uStack_d0 = 0xf;
  uStack_e8 = 0;
  if (0xf < uStack_110) {
    if ((0xfff < uStack_110 + 1) &&
       (0x1f < (ulonglong)((longlong)pppuStack_128 + (-8 - (longlong)pppuStack_128[-1])))) {
      uStack_168 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  uStack_118 = 0;
  uStack_110 = 0xf;
  pppuStack_128 = (undefined8 ***)((ulonglong)pppuStack_128 & 0xffffffffffffff00);
  if (0xf < uStack_b0) {
    if ((0xfff < uStack_b0 + 1) &&
       (0x1f < (CONCAT71(uStack_c7,uStack_c8) - *(longlong *)(CONCAT71(uStack_c7,uStack_c8) + -8)) -
               8U)) {
      uStack_168 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  uStack_b8 = 0;
  uStack_b0 = 0xf;
  uStack_c8 = 0;
  if (0xf < uStack_f0) {
    if ((0xfff < uStack_f0 + 1) &&
       (0x1f < (ulonglong)((longlong)pppuStack_108 + (-8 - (longlong)pppuStack_108[-1])))) {
      uStack_168 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  uStack_f8 = 0;
  uStack_f0 = 0xf;
  pppuStack_108 = (undefined8 ***)((ulonglong)pppuStack_108 & 0xffffffffffffff00);
  if (0xf < uStack_90) {
    if ((0xfff < uStack_90 + 1) &&
       (0x1f < (ulonglong)((longlong)apppuStack_a8[0] + (-8 - (longlong)apppuStack_a8[0][-1])))) {
      uStack_168 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  return;
}

