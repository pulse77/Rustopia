
undefined8 FUN_140b01f10(longlong param_1,longlong param_2,float *param_3,float *param_4)

{
  bool bVar1;
  char cVar2;
  ushort uVar3;
  undefined2 uVar4;
  short sVar5;
  int iVar6;
  longlong lVar7;
  undefined8 uVar8;
  longlong lVar9;
  longlong *plVar10;
  float fVar11;
  float fVar12;
  float fVar13;
  longlong *plStack_58;
  undefined4 uStack_50;
  undefined2 uStack_4c;
  undefined2 uStack_4a;
  longlong lStack_48;
  undefined8 uStack_40;
  
  if ((*(byte *)(param_1 + 400) & 1) != 0) {
    return 1;
  }
  lVar7 = FUN_140c36220();
  uVar3 = FUN_140c6d720(param_2);
  lVar7 = *(longlong *)(lVar7 + 8) + (ulonglong)uVar3 * 0x838;
  FUN_140afac30(param_1,lVar7);
  FUN_140b15e50(param_1,param_2);
  iVar6 = *(int *)(lVar7 + 4);
  if ((iVar6 == 6) ||
     (((*(uint *)(lVar7 + 0x74) & 0x8000) != 0 && ((*(byte *)(param_2 + 0x52) & 0x40) != 0)))) {
LAB_140b01fb2:
    if ((*(uint *)(param_1 + 400) & 0x400) == 0) {
      FUN_140b02940(param_1,param_2);
      return 1;
    }
LAB_140b01fce:
    if (((iVar6 != 0x10) && (iVar6 != 0x19)) && (iVar6 != 0x88)) goto LAB_140b01fe9;
LAB_140b0203b:
    if ((*(uint *)(param_1 + 400) & 0x200) == 0) {
      bVar1 = false;
      if ((*(int *)(lVar7 + 4) == 0x10) || ((*(ushort *)(param_2 + 0x52) & 0x1000) != 0)) {
        bVar1 = true;
      }
      if (bVar1) {
        FUN_140afd0c0();
      }
      else if (*(int *)(lVar7 + 4) == 0x88) {
        FUN_140afafe0();
      }
      else {
        uStack_50 = 0x772e6863;
        uStack_4c = 0x7661;
        uStack_4a = 0;
        lStack_48 = 0xe;
        uStack_40 = 0xf;
        plStack_58 = (longlong *)0x756f2f6f69647561;
        FUN_140b05ec0(param_1,&plStack_58);
        if (*(longlong *)(param_1 + 0x128) == 0) {
          *(uint *)(param_1 + 0x13c) = *(uint *)(param_1 + 0x13c) | 0x10000;
        }
        FUN_1409b8f00(param_1 + 0x368,1);
      }
      fVar11 = -*param_3;
      *param_3 = fVar11;
      if (*(char *)(param_1 + 0x139) == '\0') {
        fVar12 = DAT_14235cb70 - DAT_14235cb7c * 0.5;
        if (fVar11 < 0.0) {
          fVar13 = -fVar12;
          if (fVar11 <= -fVar12) {
            fVar13 = fVar11;
          }
        }
        else {
          fVar13 = fVar12;
          if (fVar12 <= fVar11) {
            fVar13 = fVar11;
          }
        }
        *param_3 = fVar13;
      }
      if (*(float *)(param_1 + 0x3720) - *(float *)(param_1 + 0x372c) * 0.5 != 0.0) {
        FUN_140b106c0(param_1);
      }
      return 0;
    }
  }
  else {
    if (iVar6 != 0x2d) goto LAB_140b01fce;
    if ((*(byte *)(param_2 + 0x52) & 0x40) != 0) goto LAB_140b01fb2;
LAB_140b01fe9:
    if (((*(ushort *)(param_2 + 0x52) & 0x1000) != 0) ||
       (((*(int *)(lVar7 + 4) == 0x7e || (*(int *)(lVar7 + 4) == 0x46)) &&
        ((*(ushort *)(param_2 + 0x52) & 0x40) != 0)))) goto LAB_140b0203b;
  }
  if (*(int *)(lVar7 + 4) == 0x18) {
    FUN_140af39c0(param_1,param_2,param_3,param_4);
    return 0;
  }
  lVar7 = FUN_140b3c030();
  cVar2 = FUN_140c71070(param_2,*(undefined4 *)(param_1 + 0x144),*(undefined8 *)(lVar7 + 0x110),1);
  if (cVar2 == '\0') {
    return 1;
  }
  lVar7 = FUN_140c6c5d0(param_2);
  if (*(int *)(lVar7 + 0x6c) == 5) {
    if ((0.0 < *param_3) && ((*(byte *)(param_2 + 0x52) & 0x20) == 0)) {
      return 1;
    }
    if ((*param_3 < 0.0) && ((*(byte *)(param_2 + 0x52) & 0x20) != 0)) {
      return 1;
    }
  }
  if (*(char *)(param_1 + 0x139) == '\0') {
    if (*(char *)(param_1 + 0xe1) == '\0') {
      fVar11 = 0.0;
    }
    else {
      fVar11 = -*param_3 * 0.7;
    }
  }
  else {
    fVar11 = -*param_3 * 0.01;
  }
  *param_3 = fVar11;
  lVar7 = FUN_140b3c030();
  bVar1 = false;
  lVar7 = lVar7 + 0x210;
  FUN_140c5d870(lVar7,&plStack_58);
  for (plVar10 = plStack_58;
      plVar10 != (longlong *)CONCAT26(uStack_4a,CONCAT24(uStack_4c,uStack_50));
      plVar10 = plVar10 + 1) {
    if (*(char *)(*plVar10 + 2000) != '\0') {
      bVar1 = true;
      break;
    }
  }
  if (plStack_58 != (longlong *)0x0) {
    plVar10 = plStack_58;
    if ((0xfff < (lStack_48 - (longlong)plStack_58 & 0xfffffffffffffff8U)) &&
       (plVar10 = (longlong *)plStack_58[-1],
       0x1f < (ulonglong)((longlong)plStack_58 + (-8 - (longlong)plVar10)))) {
                    /* WARNING: Subroutine does not return */
      FUN_1417c8738(0,0,0,0,0);
    }
    thunk_FUN_141833360(plVar10);
  }
  if (!bVar1) {
    if (*(int *)(param_1 + 0x2e8) != 0) {
      uVar8 = FUN_140c36220();
      lVar9 = FUN_140c35cf0(uVar8,*(undefined4 *)(param_1 + 0x2e8));
      if ((lVar9 != 0) && (*(char *)(lVar9 + 2000) != '\0')) goto LAB_140b02375;
    }
    iVar6 = FUN_140c5d7f0(lVar7,5);
    if ((((iVar6 != 0xe04) &&
         (((iVar6 = FUN_140c5d7f0(lVar7,5), iVar6 != 0x1f6a &&
           (iVar6 = FUN_140c5d7f0(lVar7,3), iVar6 != 0xe06)) &&
          (iVar6 = FUN_140c5d7f0(lVar7,3), iVar6 != 0x1f52)))) &&
        (((iVar6 = FUN_140c5d7f0(lVar7,3), iVar6 != 0x234a &&
          (iVar6 = FUN_140c5d7f0(lVar7,3), iVar6 != 0x1540)) &&
         (iVar6 = FUN_140c5d7f0(lVar7,3), iVar6 != 0x1bb6)))) &&
       ((iVar6 = FUN_140c5d7f0(lVar7,7), iVar6 != 0x1650 ||
        ((*(uint *)(param_1 + 0x194) & 0x100) == 0)))) {
      bVar1 = false;
      goto LAB_140b02378;
    }
  }
LAB_140b02375:
  bVar1 = true;
LAB_140b02378:
  lVar7 = FUN_140af9ba0(param_1);
  if (((lVar7 != 0) && (0.0 < *param_4 || *param_4 == 0.0)) && (*(char *)(param_1 + 0xe0) == '\0'))
  {
    cVar2 = false;
    uVar8 = FUN_140c36220();
    uVar4 = FUN_140c6d720(lVar7);
    lVar9 = FUN_140c35cf0(uVar8,uVar4);
    if (lVar9 != 0) {
      cVar2 = *(int *)(lVar9 + 4) == 0x91;
    }
    sVar5 = FUN_140c6d720(lVar7);
    if (sVar5 == 0x125c) {
      cVar2 = FUN_140c16a00(param_1 + 0x2f0,0x69e);
    }
    else if (!bVar1) {
      return 1;
    }
    if (cVar2 != '\0') {
      *param_4 = 0.0;
      *param_3 = 0.0;
      *(undefined4 *)(param_1 + 0xd0) = 0;
      *(undefined1 *)(param_1 + 0xe0) = 1;
      FUN_1409da7f0(param_1 + 0x368);
    }
  }
  return 1;
}

