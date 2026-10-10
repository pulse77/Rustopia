
undefined8 FUN_1400ac9f4(longlong param_1,char param_2)

{
  int iVar1;
  bool bVar2;
  char cVar3;
  short sVar4;
  ulonglong uVar5;
  float fVar6;
  undefined8 uVar7;
  float fVar8;
  undefined4 uVar9;
  
  fVar8 = 0.0;
  uVar9 = 0;
  DAT_14040a878 = DAT_14040a878 + 0.0;
  if (*(char *)(param_1 + 0x130d) != '\0') goto LAB_1400acd38;
  iVar1 = *(int *)(param_1 + 0x1258);
  if ((((iVar1 == 0x118) || (iVar1 == 0x4e8)) || (iVar1 == 0x1810)) || (iVar1 == 0x191a)) {
    bVar2 = true;
  }
  else {
    bVar2 = false;
  }
  if ((*(char *)(param_1 + 0x1294) == '\t') && (bVar2)) goto LAB_1400acd38;
  if ((*(short *)(param_1 + 0x1a) == 0x754) || (*(short *)(param_1 + 0x16) == 0xc02)) {
    DAT_14040a874 = DAT_14040a874 + 1;
    fVar8 = -5.0;
    uVar9 = 0;
    if (param_2 != '\0') {
      uVar7 = FUN_14009045c(1000);
      uVar9 = (undefined4)((ulonglong)uVar7 >> 0x20);
      fVar8 = (float)uVar7 * 2.0 - 5.0;
    }
  }
  if ((*(byte *)(param_1 + 0x1226) & 1) != 0) {
    DAT_14040a874 = DAT_14040a874 + 1;
    goto LAB_1400acd38;
  }
  uVar5 = FUN_1400b8f08(param_1);
  if ((uVar5 & 4) != 0) {
    if (param_2 != '\0') {
      uVar7 = FUN_14009045c(1000);
      uVar9 = (undefined4)((ulonglong)uVar7 >> 0x20);
      DAT_14040a878 = DAT_14040a878 + 12610.6;
      fVar8 = (float)uVar7 * 2.0 + (fVar8 - 5.0);
    }
    goto LAB_1400acd38;
  }
  if ((((*(short *)(param_1 + 0x14) == 0x1352) || (*(short *)(param_1 + 0x16) == 0x18e4)) ||
      ((*(short *)(param_1 + 0x20) == 0x17b0 || (*(short *)(param_1 + 0x10) == 0x2130)))) &&
     (fVar8 = fVar8 + -5.0, param_2 != '\0')) {
    fVar6 = (float)FUN_14009045c(1000);
    fVar8 = fVar8 + fVar6 * 2.0;
  }
  sVar4 = *(short *)(param_1 + 0x16);
  if (sVar4 == 0x1386) {
    fVar8 = fVar8 + -5.0;
  }
  if (((sVar4 == 0x1796) || (sVar4 == 0x1798)) || (sVar4 == 0x1f76)) {
    fVar8 = fVar8 + -4.0;
  }
  if (sVar4 == 0x1f52) {
    fVar8 = fVar8 + -1.0;
  }
  if (((sVar4 == 0x1832) || (sVar4 == 0x1834)) ||
     (((sVar4 == 0x1d8a || ((sVar4 == 0x1dd8 || (sVar4 == 0x1dda)))) || (sVar4 == 0x1ee2)))) {
    fVar8 = fVar8 + -4.0;
  }
  if (((((ushort)(sVar4 + 0xdf86U) < 0x37) &&
       ((0x40040000000001U >> ((ulonglong)(ushort)(sVar4 + 0xdf86U) & 0x3f) & 1) != 0)) ||
      (sVar4 == 0x21a0)) || (sVar4 == 0x226c)) {
    fVar8 = fVar8 + -5.0;
  }
  if ((sVar4 == 0x1e4c) || (sVar4 == 0x212e)) {
    fVar8 = fVar8 + 3.0;
  }
  cVar3 = FUN_14027bfd0(sVar4);
  if (cVar3 == '\0') {
    cVar3 = FUN_14027c760(*(undefined2 *)(param_1 + 0x16));
    if (cVar3 != '\0') goto LAB_1400acc9c;
    cVar3 = FUN_14027bed4(*(undefined2 *)(param_1 + 0x16));
    if (((cVar3 != '\0') || (sVar4 = *(short *)(param_1 + 0x16), sVar4 == 0x1b54)) ||
       ((sVar4 == 0x8a8 || (*(char *)(param_1 + 0x1267) != '\0')))) goto LAB_1400acc9c;
  }
  else {
LAB_1400acc9c:
    sVar4 = *(short *)(param_1 + 0x16);
    if (sVar4 != 0xc9e) {
      fVar8 = fVar8 + -3.0;
      if (((param_2 != '\0') && (sVar4 != 0x137e)) && (sVar4 != 0x212e)) {
        fVar6 = (float)FUN_14009045c(1000);
        DAT_14040a874 = DAT_14040a874 + 1;
        fVar8 = fVar8 - fVar6;
      }
      sVar4 = *(short *)(param_1 + 0x16);
      if ((sVar4 == 0x6cc) || (*(char *)(param_1 + 0x1267) != '\0')) {
        fVar8 = fVar8 + -1.0;
      }
    }
  }
  if (sVar4 == 0x1ee4) {
    if (*(short *)(param_1 + 0x1a) == 0x178c) {
      fVar8 = fVar8 + -18.0;
    }
    else {
      fVar8 = fVar8 + -9.0;
    }
  }
  if ((*(short *)(param_1 + 0x1c) == 0x218a) && ((*(byte *)(param_1 + 0x1226) & 1) == 0)) {
    fVar8 = fVar8 + -4.0;
  }
LAB_1400acd38:
  return CONCAT44(uVar9,fVar8);
}


