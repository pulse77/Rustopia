void FUN_1401b7ec8(longlong param_1,int *param_2)

{
  int iVar1;
  undefined4 uVar2;
  uint uVar3;
  int iVar4;
  undefined8 uVar5;
  char *pcVar6;
  int *piVar7;
  longlong lVar8;
  longlong lVar9;
  int local_38;
  int local_34;

  if (*param_2 == 0) {
    *param_2 = 3;
    param_2[4] = 0;
    param_2[5] = 0;
    if (*(longlong *)(param_2 + 0x10) != 0) {
      FUN_14000b018();
    }
  }
  iVar4 = param_2[4];
  iVar1 = param_2[5];
  piVar7 = param_2 + 0x24;
  if (*piVar7 == 0) {
    param_2[0x28] = 0;
    *piVar7 = 5;
    if (*(longlong *)(param_2 + 0x34) != 0) {
      FUN_14000b018(*(longlong *)(param_2 + 0x34),piVar7);
    }
  }
  uVar5 = FUN_1400a2050();
  pcVar6 = (char *)FUN_140008824(uVar5,param_2[0x28]);
  if ((*pcVar6 != '\0') && (*(longlong *)(pcVar6 + 0x18) != *(longlong *)(param_1 + 0x40))) {
    return;
  }
  FUN_1400068fc(pcVar6,1,*(undefined8 *)(param_1 + 0x40));
  local_38 = iVar4;
  local_34 = iVar1;
  piVar7 = (int *)FUN_1401b7cf4(param_1,&local_38);
  if (piVar7 == (int *)0x0) {
    return;
  }
  iVar4 = *piVar7;
  if (iVar4 != 0) {
    lVar8 = FUN_1400a20d8();
    lVar8 = (longlong)iVar4 * 0x378 + *(longlong *)(lVar8 + 8);
    FUN_1401b8284(lVar8);
    local_38 = piVar7[1];
    local_34 = piVar7[2];
    FUN_1401b8308(&local_38,lVar8);
    if ((*piVar7 == *(int *)(param_1 + 0x104)) &&
       (lVar9 = FUN_1400a6e70(), *(int *)(lVar9 + 0x114) == 0)) {
      if ((((((*(int *)(lVar8 + 4) == 0x14) || (iVar4 = *piVar7, iVar4 == 0x3d4)) || (iVar4 == 0xf2)
            ) || ((iVar4 == 0x704 || (iVar4 == 0x1c14)))) ||
          ((iVar4 - 0x10caU < 0x3b &&
           ((0x500000000000005U >> ((ulonglong)(iVar4 - 0x10caU) & 0x3f) & 1) != 0)))) ||
         (((((iVar4 == 0x1162 || (iVar4 == 0x1164)) || (iVar4 == 0x1204)) ||
           ((iVar4 == 0x1206 ||
            (((iVar4 - 0x12ecU < 0xb && ((0x555U >> (iVar4 - 0x12ecU & 0x1f) & 1) != 0)) ||
             (*(int *)(lVar8 + 4) == 0x6b)))))) ||
          (((iVar4 == 0x18c0 || (iVar4 == 0x1912)) ||
           ((iVar4 == 0x1a4e || ((iVar4 == 0x1a92 || (iVar4 == 0x5ce)))))))))) {
        uVar5 = FUN_1400a2050();
        uVar2 = FUN_1400077e8(uVar5);
        uVar3 = FUN_140008a88(uVar2);
        if (uVar3 < DAT_14040b3b8) {
          return;
        }
        DAT_14040b3a4 = DAT_14040b3a4 + 9;
        uVar5 = FUN_1400a2050();
        uVar2 = FUN_1400077e8(uVar5);
        iVar4 = FUN_140008a88(uVar2);
        DAT_14040b3b8 = iVar4 + 0x14d;
        uVar5 = FUN_1400a6e70();
        FUN_1401a9b80(uVar5,*piVar7);
        lVar8 = FUN_1400a6e70();
        lVar8 = FUN_140289fb4(lVar8 + 0x1b0,0x12);
        if (lVar8 != 0) {
          uVar5 = FUN_1400a6e70();
          FUN_1401a9860(uVar5,0x12);
          lVar8 = FUN_1400a6e70();
          FUN_14028a300(lVar8 + 0x1b0,0,0x12);
          *(undefined4 *)(param_1 + 0x104) = 0x12;
          return;
        }
      }
    }
    else {
      uVar5 = FUN_1400a6e70();
      FUN_1401a9860(uVar5,*piVar7);
    }
    FUN_1401b6dbc(param_1,*piVar7);
    return;
  }
  DAT_14040b3a8 = DAT_14040b3a8 + 118776.0;
  return;
}
