
void FUN_140b0ab70(longlong param_1)

{
  char cVar1;
  short sVar2;
  int iVar3;
  undefined8 uVar4;
  longlong lVar5;
  longlong lVar6;
  longlong lVar7;
  undefined8 *puVar8;
  ulonglong uVar9;
  byte bVar10;
  float fStackX_8;
  float fStackX_c;
  float fStackX_10;
  float fStackX_14;
  float fStack_48;
  float fStack_44;
  float fStack_40;
  float fStack_3c;
  
  uVar9 = 0;
  *(undefined4 *)(param_1 + 0x32b4) = 0;
  FUN_140b20110(param_1,&fStack_48);
  uVar4 = FUN_140c9a690();
  fStackX_8 = (fStack_40 - fStack_48) * 0.5 + fStack_48;
  fStackX_c = (fStack_3c - fStack_44) * 0.5 + fStack_44;
  lVar5 = FUN_140c9a5e0(uVar4,&fStackX_8);
  uVar4 = FUN_140c9a690();
  fStackX_10 = (fStack_40 - fStack_48) * 0.5 + fStack_48;
  fStackX_14 = ((fStack_3c - fStack_44) * 0.5 - (fStack_3c - fStack_44)) + fStack_44;
  lVar6 = FUN_140c9a5e0(uVar4,&fStackX_10);
  if (lVar5 == 0) {
    return;
  }
  if (lVar6 == 0) {
    return;
  }
  if ((((*(int *)(lVar5 + 0x60) == 3) || (*(int *)(lVar5 + 0x60) == 6)) ||
      (sVar2 = FUN_140c6d720(lVar5), sVar2 == 0x12e2)) ||
     (((sVar2 = FUN_140c6d720(lVar5), sVar2 == 0x12e4 ||
       (sVar2 = FUN_140c6d720(lVar5), sVar2 == 0x12e6)) ||
      ((*(int *)(lVar5 + 0x60) == 0xb || (*(int *)(lVar5 + 0x60) == 0xd)))))) {
    lVar7 = FUN_140b3c030();
    cVar1 = FUN_140c71070(lVar5,*(undefined4 *)(param_1 + 0x144),*(undefined8 *)(lVar7 + 0x110),0);
    if (cVar1 == '\0') {
      *(undefined1 *)(lVar5 + 0xb0) = 1;
    }
  }
  sVar2 = FUN_140c6d720(lVar5);
  if (sVar2 == 0x125a) {
    *(undefined1 *)(lVar5 + 0xb0) = 1;
  }
  else {
    sVar2 = FUN_140c6d720(lVar5);
    if (sVar2 == 0x1476) {
      bVar10 = 0;
      lVar7 = FUN_140b3c030();
      if (*(longlong *)(*(longlong *)(lVar7 + 0x110) + 0x200) != 0) {
        do {
          lVar7 = FUN_140b3c030();
          puVar8 = (undefined8 *)(*(longlong *)(lVar7 + 0x110) + 0x1f0);
          if (0xf < *(ulonglong *)(*(longlong *)(lVar7 + 0x110) + 0x208)) {
            puVar8 = (undefined8 *)*puVar8;
          }
          bVar10 = bVar10 + *(char *)((longlong)puVar8 + uVar9);
          uVar9 = (ulonglong)((int)uVar9 + 1);
          lVar7 = FUN_140b3c030();
        } while (uVar9 < *(ulonglong *)(*(longlong *)(lVar7 + 0x110) + 0x200));
      }
      *(uint *)(param_1 + 0x32b4) = (uint)bVar10 + (bVar10 / 3) * -3 + 1;
      iVar3 = FUN_140c6c560(lVar5);
      if (iVar3 == 0) {
LAB_140b0af82:
        uVar4 = 3000;
LAB_140b0afd2:
        FUN_140c744a0(lVar5,uVar4);
      }
      else {
        iVar3 = FUN_140c6c560(lVar5);
        if ((iVar3 < 0x5dc) && (iVar3 = FUN_140c6c560(lVar5), 1000 < iVar3)) {
          if (*(short *)(param_1 + 0x2e4) != 0x1472) {
            lVar7 = *(longlong *)(param_1 + 0x128);
LAB_140b0ae38:
            if (lVar7 == 0) {
LAB_140b0afb1:
              FUN_140afafa0(param_1,lVar5);
              goto LAB_140b0afda;
            }
          }
          iVar3 = FUN_140c6c560(lVar5);
joined_r0x000140b0afcb:
          if (iVar3 < 0x3fd) {
LAB_140b0afcd:
            uVar4 = 0x5dc;
            goto LAB_140b0afd2;
          }
        }
      }
    }
    else {
      sVar2 = FUN_140c6d720(lVar5);
      if (sVar2 == 0x1622) {
        iVar3 = FUN_140c6c560();
        if (iVar3 == 0) {
          FUN_140c744a0(lVar5,3000);
          *(undefined1 *)(lVar5 + 0xb0) = 1;
        }
        else {
          iVar3 = FUN_140c6c560(lVar5);
          if ((iVar3 < 2000) && (iVar3 = FUN_140c6c560(lVar5), 1000 < iVar3)) {
            lVar7 = *(longlong *)(param_1 + 0x128);
            goto LAB_140b0ae38;
          }
        }
      }
      else {
        sVar2 = FUN_140c6d720(lVar5);
        if (sVar2 == 0x27e0) {
          iVar3 = FUN_140c6c560();
          if ((iVar3 == 0) && (*(char *)(param_1 + 0x2988) != '\n')) goto LAB_140b0afcd;
          iVar3 = FUN_140c6c560(lVar5);
          if ((iVar3 < 0x2ee) && (iVar3 = FUN_140c6c560(lVar5), 500 < iVar3)) {
            if (*(longlong *)(param_1 + 0x128) == 0) goto LAB_140b0afb1;
            iVar3 = FUN_140c6c560(lVar5);
            if (iVar3 < 0x1f5) {
              uVar4 = 0x2ee;
              goto LAB_140b0afd2;
            }
          }
        }
        else {
          sVar2 = FUN_140c6d720(lVar5);
          if (((sVar2 == 0x1902) || (sVar2 = FUN_140c6d720(lVar5), sVar2 == 0x1bcc)) ||
             ((sVar2 = FUN_140c6d720(lVar5), sVar2 == 0x214e ||
              (sVar2 = FUN_140c6d720(lVar5), sVar2 == 0x2208)))) {
            lVar7 = FUN_140b3c030();
            if (*(longlong *)(*(longlong *)(lVar7 + 0x110) + 0x200) != 0) {
              do {
                FUN_140b3c030();
                uVar9 = (ulonglong)((int)uVar9 + 1);
                lVar7 = FUN_140b3c030();
              } while (uVar9 < *(ulonglong *)(*(longlong *)(lVar7 + 0x110) + 0x200));
            }
            iVar3 = FUN_140c6c560(lVar5);
            if (iVar3 == 0) goto LAB_140b0af82;
            iVar3 = FUN_140c6c560(lVar5);
            if ((0x5db < iVar3) || (iVar3 = FUN_140c6c560(lVar5), iVar3 < 0x3e9))
            goto LAB_140b0afda;
            if (*(longlong *)(param_1 + 0x128) == 0) goto LAB_140b0afb1;
            iVar3 = FUN_140c6c560(lVar5);
            goto joined_r0x000140b0afcb;
          }
          sVar2 = FUN_140c6d720(lVar5);
          if ((sVar2 == 0x1478) && (iVar3 = FUN_140c6c560(lVar5), iVar3 == 0)) {
            uVar4 = 3000;
            goto LAB_140b0afd2;
          }
        }
      }
    }
  }
LAB_140b0afda:
  sVar2 = FUN_140c6d720(lVar6);
  if (sVar2 != 0x1c76) goto LAB_140b0b05b;
  iVar3 = FUN_140c6c560(lVar6);
  if (iVar3 == 0) {
    uVar4 = 2000;
  }
  else {
    iVar3 = FUN_140c6c560(lVar6);
    if ((0x4e1 < iVar3) || (iVar3 = FUN_140c6c560(lVar6), iVar3 < 0xfb)) goto LAB_140b0b05b;
    sVar2 = FUN_140c6d720(lVar5);
    if (sVar2 != 6) {
      if (*(longlong *)(param_1 + 0x128) == 0) {
        FUN_140afafa0(param_1,lVar5);
      }
      goto LAB_140b0b05b;
    }
    iVar3 = FUN_140c6c560(lVar6);
    if (400 < iVar3) goto LAB_140b0b05b;
    uVar4 = 0;
  }
  FUN_140c744a0(lVar6,uVar4);
LAB_140b0b05b:
  sVar2 = FUN_140c6d720(lVar6);
  if (((sVar2 == 0x1d64) && ((*(byte *)(lVar6 + 0x52) & 0x40) != 0)) &&
     (iVar3 = FUN_140c6c560(lVar6), iVar3 == 0)) {
    FUN_140c744a0(lVar6,2000);
  }
  if (((*(short *)(lVar5 + 0x50) != 0) &&
      (lVar6 = FUN_140c6c4f0(lVar5), *(int *)(lVar6 + 4) == 0x16)) &&
     ((*(int *)(lVar6 + 100) != 5 || (*(longlong *)(param_1 + 0x36d0) != lVar5)))) {
    *(undefined1 *)(lVar5 + 0xb8) = 1;
  }
  return;
}

