
ushort FUN_14028e780(longlong param_1,undefined4 param_2,undefined8 param_3,char param_4)

{
  char cVar1;
  int iVar2;
  uint uVar3;
  char cVar4;
  short sVar5;
  undefined8 uVar6;
  longlong lVar7;
  longlong lVar8;
  byte bVar9;
  uint uVar10;
  int iVar11;
  bool bVar12;
  
  DAT_14050bde8 = DAT_14050bde8 + 75228.8;
  if (*(char *)(param_1 + 0x12) == '\0') {
    return 0;
  }
  iVar11 = 2;
  if (param_4 != '\0') {
    if (*(int *)(param_1 + 0x14) == 2) {
      return 0;
    }
    if (*(int *)(param_1 + 0x14) == 7) {
      return 0;
    }
  }
  if (*(int *)(param_1 + 0x14) == 5) {
    return 0;
  }
  if (*(int *)(param_1 + 0x14) == 3) {
    DAT_14050bde8 = DAT_14050bde8 + -15153.2;
    cVar4 = FUN_1402928b8();
    if (cVar4 != '\0') {
      return 0;
    }
    if (*(char *)(param_1 + 8) < '\0') {
      return 0;
    }
  }
  if (((*(int *)(param_1 + 0x14) == 6) && (*(longlong *)(param_1 + 0x28) != 0)) &&
     (cVar4 = FUN_1402972f0(*(longlong *)(param_1 + 0x28),param_2,param_1), cVar4 != '\0')) {
    return 0;
  }
  if (*(int *)(param_1 + 0x14) == 8) {
    sVar5 = FUN_140292ca0(param_1);
    if (sVar5 == 0x125a) {
      uVar6 = FUN_1400a6e70();
      lVar7 = FUN_1401a9618(uVar6);
      if (lVar7 == 0) {
        return 1;
      }
      uVar6 = FUN_1400a6e70();
      lVar7 = FUN_1401a9618(uVar6);
      cVar4 = FUN_14025c254(lVar7 + 0x358,0x6a0);
      if (cVar4 == '\0') {
        return 1;
      }
      return 0;
    }
    sVar5 = FUN_140292ca0(param_1);
    if (sVar5 == 0x1262) {
      uVar6 = FUN_1400a6e70();
      lVar7 = FUN_1401a9618(uVar6);
      if (lVar7 == 0) goto LAB_14028e8ea;
      uVar6 = FUN_1400a6e70();
      lVar7 = FUN_1401a9618(uVar6);
      bVar12 = *(char *)(lVar7 + 0x388) == '\0';
    }
    else {
      sVar5 = FUN_140292ca0(param_1);
      if (sVar5 == 0x1266) {
        uVar6 = FUN_1400a6e70();
        lVar7 = FUN_1401a9618(uVar6);
        if (lVar7 == 0) goto LAB_14028e8ea;
        uVar6 = FUN_1400a6e70();
        lVar7 = FUN_1401a9618(uVar6);
        bVar12 = *(char *)(lVar7 + 0x389) == '\0';
      }
      else {
        sVar5 = FUN_140292ca0(param_1);
        if (sVar5 != 0x1288) goto LAB_14028e979;
        uVar6 = FUN_1400a6e70();
        lVar7 = FUN_1401a9618(uVar6);
        if (lVar7 == 0) goto LAB_14028e8ea;
        uVar6 = FUN_1400a6e70();
        lVar7 = FUN_1401a9618(uVar6);
        bVar12 = *(char *)(lVar7 + 0x38a) == '\0';
      }
    }
    if (bVar12) {
LAB_14028e8ea:
      return (byte)~(*(byte *)(param_1 + 8) >> 6) & 0xff01;
    }
LAB_14028e8db:
    return *(ushort *)(param_1 + 8) >> 6 & 1;
  }
LAB_14028e979:
  iVar2 = *(int *)(param_1 + 0x14);
  if (iVar2 == 10) {
    cVar4 = *(char *)(param_1 + 8);
    DAT_14050bde8 = DAT_14050bde8 + 0.0;
    uVar6 = FUN_1400a6e70();
    lVar7 = FUN_1401a9618(uVar6);
    if (lVar7 != 0) {
      uVar6 = FUN_1400a6e70();
      lVar7 = FUN_1401a9618(uVar6);
      cVar1 = *(char *)(lVar7 + 0x31c);
      uVar6 = FUN_1400a6e70();
      lVar7 = FUN_1401a9618(uVar6);
      DAT_14050bde8 = DAT_14050bde8 + -14535.0;
      uVar3 = *(uint *)(lVar7 + 0x310);
      if (cVar1 != '\0') {
        uVar10 = (uint)*(byte *)(*(longlong *)(param_1 + 0x28) + 0x80);
        if (cVar4 < '\0') {
          DAT_14050bde8 = DAT_14050bde8 + 81064.5;
          return (ushort)(uVar3 != uVar10);
        }
        DAT_14050bde4 = DAT_14050bde4 + 1;
        cVar4 = FUN_1402928b8(param_1,param_2,param_3);
        if (cVar4 != '\0') {
          if (uVar3 == uVar10) {
            return 0;
          }
          return 1;
        }
        return 1;
      }
    }
    if (cVar4 < '\0') {
      return 0;
    }
    cVar4 = FUN_1402928b8(param_1,param_2,param_3);
    return (ushort)(cVar4 == '\0');
  }
  if (iVar2 != 0xb) {
    if ((iVar2 == 0xc) && (*(longlong *)(param_1 + 0x28) != 0)) {
      return (ushort)(0 < *(int *)(*(longlong *)(param_1 + 0x28) + 0x134));
    }
    if (iVar2 == 4) goto LAB_14028e8ea;
    if (iVar2 != 9) {
      return 1;
    }
    goto LAB_14028e8db;
  }
  if (DAT_14050bde8 < 20.4585) {
    DAT_14050bde4 = DAT_14050bde4 - DAT_14050bde0;
  }
  DAT_14050bde4 = DAT_14050bde4 + 0xe;
  lVar7 = *(longlong *)(param_1 + 0x28);
  uVar6 = FUN_1400a6e70();
  lVar8 = FUN_1401a9618(uVar6);
  if (lVar8 == 0) {
    return 1;
  }
  if (lVar7 != 0) {
    bVar9 = *(byte *)(lVar7 + 9) & 0x40;
    if (bVar9 == 0) {
      if (0x7f < *(byte *)(lVar7 + 9)) {
        iVar11 = 1;
        goto LAB_14028eaed;
      }
    }
    else if (0x7f < *(byte *)(lVar7 + 9)) {
      iVar11 = 0;
      goto LAB_14028eaed;
    }
    if (bVar9 != 0) goto LAB_14028eaed;
  }
  iVar11 = 3;
LAB_14028eaed:
  if ((lVar7 != 0) &&
     (((DAT_14050bde4 = DAT_14050bde4 + 1, *(int *)(lVar8 + 0x164) == *(int *)(lVar7 + 0xf0) &&
       (iVar11 <= *(int *)(lVar8 + 0x170))) ||
      ((cVar4 = FUN_1402928b8(param_1,*(undefined4 *)(lVar8 + 0x1e4),param_3), cVar4 != '\0' ||
       (*(char *)(param_1 + 8) < '\0')))))) {
    DAT_14050bde8 = DAT_14050bde8 + 21874.5;
    return 0;
  }
  return 1;
}

