// function: FUN_14107bf50 @ 14107bf50
// callers:
// STRING 140dc0aa0 = H..H.X.H.p.H.x UATAUAVAWH..X...H....
// STRING 14107c02a = .W...D$h.W....L$xM.}...
// STRING 14107c06b = H.K....X.H..H.D$hL.|$xH.].M..I..H...]..
// STRING 14107c07c = L.|$xH.].M..I..H...]..
// STRING 14107c463 = .H.[..H.\$ E3.E3.3.3..;Go
// STRING 1411a6480 = H.L$.H.T$.L.D$.L.L$ SW.h(
// STRING 14124e180 = H.\$.H.t$.H.|$ UATAUAVAWH.l$.H...
// STRING 142221bc0 = .d)]R.

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14107bf50(longlong param_1)

{
  ulonglong uVar1;
  longlong lVar2;
  ulonglong uVar3;
  ulonglong uVar4;
  char cVar5;
  undefined8 ****ppppuVar6;
  ulonglong *puVar7;
  longlong lVar8;
  longlong *plVar9;
  ulonglong uVar10;
  undefined8 *puVar11;
  undefined1 auStack_168 [32];
  undefined8 uStack_148;
  undefined1 uStack_140;
  undefined1 auStack_138 [8];
  undefined *puStack_130;
  longlong lStack_128;
  undefined8 ***pppuStack_120;
  undefined8 uStack_118;
  ulonglong uStack_110;
  ulonglong uStack_108;
  undefined8 ***pppuStack_100;
  undefined8 uStack_f8;
  ulonglong uStack_f0;
  ulonglong uStack_e8;
  ulonglong uStack_e0;
  ulonglong uStack_d8;
  ulonglong uStack_d0;
  ulonglong uStack_c8;
  ulonglong uStack_c0;
  ulonglong uStack_b8;
  ulonglong uStack_b0;
  ulonglong uStack_a8;
  ulonglong uStack_a0;
  ulonglong uStack_98;
  ulonglong uStack_90;
  ulonglong uStack_88;
  ulonglong uStack_80;
  ulonglong uStack_78;
  ulonglong uStack_70;
  ulonglong uStack_68;
  undefined8 ***apppuStack_60 [2];
  undefined4 uStack_50;
  ulonglong uStack_48;
  ulonglong uStack_40;
  
  uStack_40 = DAT_142221bc0 ^ (ulonglong)auStack_168;
  FUN_1411a6480(&UNK_141d68390);
  puStack_130 = &UNK_141d67e28;
  func_0x000140dc0aa0(&puStack_130,apppuStack_60);
  uVar4 = _UNK_141c37d78;
  uVar3 = _DAT_141c37d70;
  uStack_118 = 0;
  uStack_110 = _DAT_141c37d70;
  uStack_108 = _UNK_141c37d78;
  pppuStack_120 = (undefined8 ****)0x0;
  ppppuVar6 = apppuStack_60;
  if (0xf < uStack_48) {
    ppppuVar6 = (undefined8 ****)apppuStack_60[0];
  }
  func_0x00014124e180(auStack_138,ppppuVar6,uStack_50,&pppuStack_120);
  lVar8 = *(longlong *)(param_1 + 0x3a0);
  puVar11 = (undefined8 *)(lVar8 + 0x568);
  plVar9 = (longlong *)(param_1 + 0x3c0);
  lVar2 = *(longlong *)(param_1 + 0x3d0);
  if (0x7fffffffffffffffU - lVar2 < 3) {
                    /* WARNING: Subroutine does not return */
    FUN_14063c1b0();
  }
  if (0xf < *(ulonglong *)(param_1 + 0x3d8)) {
    plVar9 = (longlong *)*plVar9;
  }
  pppuStack_100 = (undefined8 ****)0x0;
  uStack_f8 = 0;
  uStack_f0 = 0;
  uStack_e8 = 0;
  uVar1 = lVar2 + 3;
  uVar10 = 0xf;
  ppppuVar6 = &pppuStack_100;
  if (0xf < uVar1) {
    uVar10 = uVar1 | 0xf;
    if (uVar10 < 0x8000000000000000) {
      if (uVar10 < 0x16) {
        uVar10 = 0x16;
      }
    }
    else {
      uVar10 = 0x7fffffffffffffff;
    }
    ppppuVar6 = (undefined8 ****)FUN_140607280(uVar10 + 1);
    pppuStack_100 = ppppuVar6;
  }
  uStack_f0 = uVar1;
  uStack_e8 = uVar10;
  FUN_14196d7f0(ppppuVar6,plVar9,lVar2);
  *(short *)((longlong)ppppuVar6 + lVar2) = (short)_DAT_141d683dc;
  *(char *)((longlong)ppppuVar6 + lVar2 + 2) = (char)((uint)_DAT_141d683dc >> 0x10);
  *(undefined1 *)((longlong)ppppuVar6 + uVar1) = 0;
  if (0xf < *(ulonglong *)(lVar8 + 0x580)) {
    puVar11 = (undefined8 *)*puVar11;
  }
  puVar7 = (ulonglong *)FUN_14078c5d0(&pppuStack_100,puVar11,*(undefined8 *)(lVar8 + 0x578));
  uStack_a0 = *puVar7;
  uStack_98 = puVar7[1];
  uStack_90 = puVar7[2];
  uStack_88 = puVar7[3];
  puVar7[2] = 0;
  puVar7[3] = 0xf;
  *(undefined1 *)puVar7 = 0;
  plVar9 = (longlong *)(param_1 + 0x418);
  if (0xf < *(ulonglong *)(param_1 + 0x430)) {
    plVar9 = (longlong *)*plVar9;
  }
  puVar7 = (ulonglong *)FUN_14078c5d0(&uStack_a0,plVar9,*(undefined8 *)(param_1 + 0x428));
  uStack_c0 = *puVar7;
  uStack_b8 = puVar7[1];
  uStack_b0 = puVar7[2];
  uStack_a8 = puVar7[3];
  puVar7[2] = 0;
  puVar7[3] = 0xf;
  *(undefined1 *)puVar7 = 0;
  puVar7 = (ulonglong *)FUN_14078c5d0(&uStack_c0,&UNK_141d683d0,8);
  uStack_e0 = *puVar7;
  uStack_d8 = puVar7[1];
  uStack_d0 = puVar7[2];
  uStack_c8 = puVar7[3];
  puVar7[2] = 0;
  puVar7[3] = 0xf;
  *(undefined1 *)puVar7 = 0;
  puVar7 = (ulonglong *)FUN_14078c5d0(&uStack_e0,&UNK_141d683a8,0x20);
  uStack_80 = *puVar7;
  uStack_78 = puVar7[1];
  uStack_70 = puVar7[2];
  uStack_68 = puVar7[3];
  puVar7[2] = 0;
  puVar7[3] = 0xf;
  *(undefined1 *)puVar7 = 0;
  if (0xf < uStack_c8) {
    if ((0xfff < uStack_c8 + 1) && (0x1f < (uStack_e0 - *(longlong *)(uStack_e0 - 8)) - 8)) {
      uStack_148 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  uStack_d0 = uVar3;
  uStack_c8 = uVar4;
  uStack_e0 = uStack_e0 & 0xffffffffffffff00;
  if (0xf < uStack_a8) {
    if ((0xfff < uStack_a8 + 1) && (0x1f < (uStack_c0 - *(longlong *)(uStack_c0 - 8)) - 8)) {
      uStack_148 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  uStack_b0 = uVar3;
  uStack_a8 = uVar4;
  uStack_c0 = uStack_c0 & 0xffffffffffffff00;
  if (0xf < uStack_88) {
    if ((0xfff < uStack_88 + 1) && (0x1f < (uStack_a0 - *(longlong *)(uStack_a0 - 8)) - 8)) {
      uStack_148 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  uStack_90 = uVar3;
  uStack_88 = uVar4;
  uStack_a0 = uStack_a0 & 0xffffffffffffff00;
  if (0xf < uStack_e8) {
    if ((0xfff < uStack_e8 + 1) &&
       (0x1f < (ulonglong)((longlong)pppuStack_100 + (-8 - (longlong)pppuStack_100[-1])))) {
      uStack_148 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  uStack_f0 = uVar3;
  uStack_e8 = uVar4;
  pppuStack_100 = (undefined8 ***)((ulonglong)pppuStack_100 & 0xffffffffffffff00);
  lVar8 = lRam0000000142215150;
  lVar2 = _DAT_14242a870;
  if ((_DAT_14242a870 == 0) &&
     (lStack_128 = FUN_14175de24(0x18), lVar8 = 0, lVar2 = 0, lStack_128 != 0)) {
    lVar8 = func_0x000140d92ee0(lStack_128);
    lVar2 = lVar8;
  }
  _DAT_14242a870 = lVar2;
  lRam0000000142215150 = lVar8;
  uStack_148 = *(undefined8 *)(param_1 + 1000);
  ppppuVar6 = &pppuStack_120;
  if (0xf < uStack_108) {
    ppppuVar6 = (undefined8 ****)pppuStack_120;
  }
  uStack_140 = 1;
  cVar5 = func_0x000140d93950(_DAT_14242a870,&uStack_80,ppppuVar6,uStack_110 & 0xffffffff);
  if (cVar5 != '\0') {
    func_0x00014107d790(param_1);
  }
  if (0xf < uStack_68) {
    if ((0xfff < uStack_68 + 1) && (0x1f < (uStack_80 - *(longlong *)(uStack_80 - 8)) - 8)) {
      uStack_148 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  uStack_70 = uVar3;
  uStack_68 = uVar4;
  uStack_80 = uStack_80 & 0xffffffffffffff00;
  if (0xf < uStack_108) {
    if ((0xfff < uStack_108 + 1) &&
       (0x1f < (ulonglong)((longlong)pppuStack_120 + (-8 - (longlong)pppuStack_120[-1])))) {
      uStack_148 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  uStack_110 = uVar3;
  uStack_108 = uVar4;
  pppuStack_120 = (undefined8 ***)((ulonglong)pppuStack_120 & 0xffffffffffffff00);
  if (0xf < uStack_48) {
    if ((0xfff < uStack_48 + 1) &&
       (0x1f < (ulonglong)((longlong)apppuStack_60[0] + (-8 - (longlong)apppuStack_60[0][-1])))) {
      uStack_148 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  FUN_14175e520(uStack_40 ^ (ulonglong)auStack_168);
  return;
}


