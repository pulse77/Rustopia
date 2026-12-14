undefined8 FUN_140243f2c(longlong param_1,longlong param_2,float *param_3,float *param_4)

{
  char cVar1;
  ushort uVar2;
  short sVar3;
  int iVar4;
  longlong lVar5;
  longlong lVar6;
  undefined8 uVar7;
  byte bVar8;
  undefined1 uVar9;
  float fVar10;
  
  if ((*(byte *)(param_1 + 0x230) & 1) != 0) {
    return 1;
  }
  uVar2 = FUN_140292ca0(param_2);
  lVar5 = FUN_1400a20d8();
  lVar5 = (ulonglong)uVar2 * 0x378 + *(longlong *)(lVar5 + 8);
  FUN_1402516cc(param_1,lVar5);
  FUN_140251c90(param_1,param_2);
  iVar4 = *(int *)(lVar5 + 4);
  if ((((iVar4 == 6) ||
       (((*(uint *)(lVar5 + 0x74) >> 0xf & 1) != 0 && ((*(byte *)(param_2 + 8) >> 6 & 1) != 0)))) ||
      ((iVar4 == 0x2d && ((*(byte *)(param_2 + 8) >> 6 & 1) != 0)))) &&
     ((*(uint *)(param_1 + 0x230) >> 10 & 1) == 0)) {
    FUN_140247398(param_1,param_2);
    return 1;
  }
  if ((((((iVar4 == 0x10) || (iVar4 == 0x19)) ||
        (((byte)((ushort)*(undefined2 *)(param_2 + 8) >> 0xc) & 1) != 0)) ||
       ((bVar8 = (byte)*(undefined2 *)(param_2 + 8), iVar4 == 0x7e && ((bVar8 >> 6 & 1) != 0)))) ||
      ((iVar4 == 0x46 && ((bVar8 >> 6 & 1) != 0)))) && ((*(uint *)(param_1 + 0x230) >> 9 & 1) == 0))
  {
    uVar9 = 0;
    if ((iVar4 == 0x10) || (((byte)((ushort)*(undefined2 *)(param_2 + 8) >> 0xc) & 1) != 0)) {
      uVar9 = 1;
    }
    FUN_1402447dc(param_1,param_3,param_4,uVar9);
    return 0;
  }
  if (iVar4 == 0x18) {
    FUN_140250794(param_1,param_2,param_3,param_4);
    return 0;
  }
  lVar5 = FUN_1400a6e70();
  cVar1 = FUN_14028e780(param_2,*(undefined4 *)(param_1 + 0x1e4),*(undefined8 *)(lVar5 + 0x128),1);
  if (cVar1 == '\0') {
    return 1;
  }
  uVar2 = *(ushort *)(param_2 + 4);
  lVar5 = FUN_1400a20d8();
  if (*(int *)((ulonglong)uVar2 * 0x378 + 0x6c + *(longlong *)(lVar5 + 8)) == 5) {
    if ((0.0 < *param_3) && ((*(byte *)(param_2 + 8) >> 5 & 1) == 0)) {
      return 1;
    }
    if ((*param_3 < 0.0) && ((*(byte *)(param_2 + 8) >> 5 & 1) != 0)) {
      return 1;
    }
  }
  if (*(char *)(param_1 + 0x1d9) == '\0') {
    if (*(char *)(param_1 + 0x185) != '\0') {
      fVar10 = *param_3 * -0.7;
      goto LAB_140244111;
    }
    *param_3 = 0.0;
  }
  else {
    fVar10 = *param_3 * -0.01;
LAB_140244111:
    *param_3 = fVar10;
  }
  lVar5 = FUN_1402461bc(param_1);
  if (lVar5 == 0) {
    return 1;
  }
  if (*param_4 < 0.0) {
    return 1;
  }
  if (*(char *)(param_1 + 0x184) != '\0') {
    return 1;
  }
  lVar6 = FUN_1400a6e70();
  iVar4 = FUN_14028a970(lVar6 + 0x1b0,5);
  if (iVar4 == 0xe04) {
LAB_140244222:
    sVar3 = FUN_140292ca0(lVar5);
    if (sVar3 == 0xe02) goto LAB_14024427e;
  }
  else {
    lVar6 = FUN_1400a6e70();
    iVar4 = FUN_14028a970(lVar6 + 0x1b0,5);
    if (iVar4 == 0x1f6a) goto LAB_140244222;
    lVar6 = FUN_1400a6e70();
    iVar4 = FUN_14028a970(lVar6 + 0x1b0,3);
    if (iVar4 == 0xe06) goto LAB_140244222;
    lVar6 = FUN_1400a6e70();
    iVar4 = FUN_14028a970(lVar6 + 0x1b0,3);
    if (iVar4 == 0x1f52) goto LAB_140244222;
    lVar6 = FUN_1400a6e70();
    iVar4 = FUN_14028a970(lVar6 + 0x1b0,3);
    if (iVar4 == 0x1540) goto LAB_140244222;
    lVar6 = FUN_1400a6e70();
    iVar4 = FUN_14028a970(lVar6 + 0x1b0,3);
    if (iVar4 == 0x1bb6) goto LAB_140244222;
    lVar6 = FUN_1400a6e70();
    iVar4 = FUN_14028a970(lVar6 + 0x1b0,7);
    if ((iVar4 == 0x1650) && ((*(uint *)(param_1 + 0x234) >> 8 & 1) != 0)) goto LAB_140244222;
  }
  sVar3 = FUN_140292ca0(lVar5);
  if (sVar3 != 0x125c) {
    return 1;
  }
  uVar7 = FUN_1400a6e70();
  lVar5 = FUN_1401a9618(uVar7);
  if (lVar5 == 0) {
    return 1;
  }
  uVar7 = FUN_1400a6e70();
  lVar5 = FUN_1401a9618(uVar7);
  cVar1 = FUN_14025c254(lVar5 + 0x358,0x69e);
  if (cVar1 == '\0') {
    return 1;
  }
LAB_14024427e:
  DAT_14040b7b0 = DAT_14040b7b0 + 113324.0;
  *param_4 = 0.0;
  DAT_14040b7b0 = DAT_14040b7b0 + 1.0;
  *param_3 = 0.0;
  *(undefined4 *)(param_1 + 0x174) = 0;
  *(undefined1 *)(param_1 + 0x184) = 1;
  FUN_1400b8894(param_1 + 0x3c8);
  return 1;
}
