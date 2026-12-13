// function: FUN_14107d2e1 @ 14107d2e1
// callers:
// STRING 14107d33c = L.M.H..H.L$0.3..
// STRING 14107d36c = H.........H;.....
// STRING 14107d39e = H..H...H;.w.H....
// STRING 14107d3e5 = .W...E....u..E.
// STRING 14107d70c = ...[..L.|$ E3.E3.3.3...4o
// STRING 1411a6480 = H.L$.H.T$.L.D$.L.L$ SW.h(
// STRING 14124e180 = H.\$.H.t$.H.|$ UATAUAVAWH.l$.H...
// STRING 142221bc0 = .d)]R.

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14107d2e1(longlong param_1,longlong *param_2,undefined8 *param_3)

{
  undefined8 *puVar1;
  ulonglong uVar2;
  longlong lVar3;
  longlong lVar4;
  longlong lVar5;
  longlong lVar6;
  char cVar7;
  ulonglong uVar8;
  longlong lVar9;
  longlong *plVar10;
  undefined8 ****ppppuVar11;
  longlong *plVar12;
  ulonglong uVar13;
  longlong *unaff_RBP;
  longlong lVar14;
  undefined1 auStack_170 [32];
  undefined8 uStack_150;
  undefined1 uStack_148;
  undefined1 auStack_140 [16];
  undefined *puStack_130;
  undefined8 uStack_128;
  undefined8 uStack_120;
  undefined8 ***pppuStack_110;
  longlong lStack_108;
  ulonglong uStack_100;
  ulonglong uStack_f8;
  
  unaff_RBP[10] = DAT_142221bc0 ^ (ulonglong)auStack_170;
  FUN_1411a6480(&UNK_141d68470);
  unaff_RBP[-8] = 0;
  unaff_RBP[-7] = 0;
  lVar6 = _UNK_141c37d78;
  lVar5 = _DAT_141c37d70;
  unaff_RBP[-6] = _DAT_141c37d70;
  unaff_RBP[-5] = lVar6;
  *(undefined1 *)(unaff_RBP + -8) = 0;
  puVar1 = param_3 + 2;
  if (0xf < (ulonglong)param_3[3]) {
    param_3 = (undefined8 *)*param_3;
  }
  func_0x00014124e180(auStack_140,param_3,*(undefined4 *)puVar1,unaff_RBP + -8);
  pppuStack_110 = (undefined8 ***)0x0;
  lStack_108 = 0;
  uStack_100 = 0;
  uStack_f8 = 0;
  uVar2 = param_2[2];
  if (0xf < (ulonglong)param_2[3]) {
    param_2 = (longlong *)*param_2;
  }
  if (0x7fffffffffffffff < uVar2) {
                    /* WARNING: Subroutine does not return */
    FUN_14063c1b0();
  }
  if (uVar2 < 0x10) {
    uStack_f8 = 0xf;
    pppuStack_110 = (undefined8 ***)*param_2;
    lStack_108 = param_2[1];
    uStack_100 = uVar2;
  }
  else {
    uVar8 = uVar2 | 0xf;
    uVar13 = 0x7fffffffffffffff;
    if ((uVar8 < 0x8000000000000000) && (uVar13 = uVar8, uVar8 < 0x16)) {
      uVar13 = 0x16;
    }
    pppuStack_110 = (undefined8 ***)FUN_140607280(uVar13 + 1);
    uStack_100 = uVar2;
    uStack_f8 = uVar13;
    FUN_14196d7f0(pppuStack_110,param_2,uVar2 + 1);
  }
  unaff_RBP[-0x10] = 0;
  unaff_RBP[-0xf] = 0;
  unaff_RBP[-0xe] = lVar5;
  unaff_RBP[-0xd] = lVar6;
  *(undefined1 *)(unaff_RBP + -0x10) = 0;
  ppppuVar11 = &pppuStack_110;
  if (0xf < uStack_f8) {
    ppppuVar11 = (undefined8 ****)pppuStack_110;
  }
  func_0x00014124e180(auStack_140,ppppuVar11,uStack_100 & 0xffffffff,unaff_RBP + -0x10);
  unaff_RBP[-0xc] = 0;
  unaff_RBP[-0xb] = 0;
  unaff_RBP[-10] = lVar5;
  unaff_RBP[-9] = lVar6;
  *(undefined1 *)(unaff_RBP + -0xc) = 0;
  lVar3 = *(longlong *)(param_1 + 0x3a0);
  lVar9 = param_1 + 0x3c0;
  if (0xf < *(ulonglong *)(param_1 + 0x3d8)) {
    lVar9 = *(longlong *)(param_1 + 0x3c0);
  }
  lVar4 = *(longlong *)(param_1 + 0x3d0);
  lVar14 = lVar3 + 0x568;
  if (0xf < *(ulonglong *)(lVar3 + 0x580)) {
    lVar14 = *(longlong *)(lVar3 + 0x568);
  }
  lVar3 = *(longlong *)(lVar3 + 0x578);
  plVar12 = unaff_RBP + -0x10;
  if (0xf < (ulonglong)unaff_RBP[-0xd]) {
    plVar12 = (longlong *)unaff_RBP[-0x10];
  }
  plVar10 = unaff_RBP + -8;
  if (0xf < (ulonglong)unaff_RBP[-5]) {
    plVar10 = (longlong *)unaff_RBP[-8];
  }
  *unaff_RBP = lVar9;
  unaff_RBP[1] = lVar4;
  unaff_RBP[2] = lVar14;
  unaff_RBP[3] = lVar3;
  unaff_RBP[4] = (longlong)&UNK_141d68488;
  unaff_RBP[5] = (longlong)puStack_130;
  unaff_RBP[6] = (longlong)plVar12;
  unaff_RBP[7] = unaff_RBP[-0xe];
  unaff_RBP[8] = (longlong)plVar10;
  unaff_RBP[9] = unaff_RBP[-6];
  uStack_120 = 0xddcdd;
  puStack_130 = &UNK_141d684a0;
  uStack_128 = 0x1b;
  FUN_14128e690(unaff_RBP + -4,&puStack_130,&uStack_120);
  lVar9 = lRam0000000142215150;
  lVar3 = _DAT_14242a870;
  if ((_DAT_14242a870 == 0) &&
     (puStack_130 = (undefined *)FUN_14175de24(0x18), lVar9 = 0, lVar3 = 0,
     puStack_130 != (undefined *)0x0)) {
    lVar9 = func_0x000140d92ee0(puStack_130);
    lVar3 = lVar9;
  }
  _DAT_14242a870 = lVar3;
  lRam0000000142215150 = lVar9;
  uStack_150 = *(undefined8 *)(param_1 + 1000);
  plVar12 = unaff_RBP + -0xc;
  if (0xf < (ulonglong)unaff_RBP[-9]) {
    plVar12 = (longlong *)unaff_RBP[-0xc];
  }
  uStack_148 = 1;
  cVar7 = func_0x000140d93950(_DAT_14242a870,unaff_RBP + -4,plVar12,(int)unaff_RBP[-10]);
  if (cVar7 != '\0') {
    func_0x00014107d790(param_1);
  }
  if (0xf < (ulonglong)unaff_RBP[-1]) {
    if ((0xfff < unaff_RBP[-1] + 1U) &&
       (0x1f < (unaff_RBP[-4] - *(longlong *)(unaff_RBP[-4] + -8)) - 8U)) {
      uStack_150 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  unaff_RBP[-2] = lVar5;
  unaff_RBP[-1] = lVar6;
  *(undefined1 *)(unaff_RBP + -4) = 0;
  if (0xf < (ulonglong)unaff_RBP[-9]) {
    if ((0xfff < unaff_RBP[-9] + 1U) &&
       (0x1f < (unaff_RBP[-0xc] - *(longlong *)(unaff_RBP[-0xc] + -8)) - 8U)) {
      uStack_150 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  unaff_RBP[-10] = lVar5;
  unaff_RBP[-9] = lVar6;
  *(undefined1 *)(unaff_RBP + -0xc) = 0;
  if (0xf < (ulonglong)unaff_RBP[-0xd]) {
    if ((0xfff < unaff_RBP[-0xd] + 1U) &&
       (0x1f < (unaff_RBP[-0x10] - *(longlong *)(unaff_RBP[-0x10] + -8)) - 8U)) {
      uStack_150 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  unaff_RBP[-0xe] = lVar5;
  unaff_RBP[-0xd] = lVar6;
  *(undefined1 *)(unaff_RBP + -0x10) = 0;
  if (0xf < uStack_f8) {
    if ((0xfff < uStack_f8 + 1) &&
       (0x1f < (ulonglong)((longlong)pppuStack_110 + (-8 - (longlong)pppuStack_110[-1])))) {
      uStack_150 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  uStack_100 = lVar5;
  uStack_f8 = lVar6;
  pppuStack_110 = (undefined8 ***)((ulonglong)pppuStack_110 & 0xffffffffffffff00);
  if (0xf < (ulonglong)unaff_RBP[-5]) {
    if ((0xfff < unaff_RBP[-5] + 1U) &&
       (0x1f < (unaff_RBP[-8] - *(longlong *)(unaff_RBP[-8] + -8)) - 8U)) {
      uStack_150 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  FUN_14175e520(unaff_RBP[10] ^ (ulonglong)auStack_170);
  return;
}


