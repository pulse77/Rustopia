/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 FUN_140b02460(longlong param_1,longlong param_2,float *param_3,float *param_4)

{
  int iVar1;
  bool bVar2;
  ushort uVar3;
  short sVar4;
  longlong lVar5;
  longlong lVar6;
  undefined8 uVar7;
  undefined4 *puVar8;
  float fVar9;
  float fVar10;
  float fVar11;
  undefined1 auStackX_8 [8];
  undefined8 uStack_88;
  undefined4 uStack_80;
  undefined2 uStack_7c;
  undefined2 uStack_7a;
  undefined8 uStack_78;
  undefined8 uStack_70;
  
  if ((*(byte *)(param_1 + 400) & 1) != 0) {
    return 1;
  }
  lVar5 = FUN_140c36220();
  uVar3 = FUN_140c6d720(param_2);
  puVar8 = (undefined4 *)((ulonglong)uVar3 * 0x838 + *(longlong *)(lVar5 + 8));
  FUN_140afac30(param_1,puVar8);
  FUN_140b15e50(param_1,param_2);
  iVar1 = puVar8[1];
  if ((iVar1 == 6) || (((puVar8[0x1d] & 0x8000) != 0 && ((*(byte *)(param_2 + 0x52) & 0x40) != 0))))
  {
LAB_140b024ff:
    if ((*(uint *)(param_1 + 400) & 0x400) == 0) {
      FUN_140b02940(param_1,param_2);
      return 1;
    }
LAB_140b02539:
    if (((iVar1 != 0x10) && (iVar1 != 0x19)) && (iVar1 != 0x88)) goto LAB_140b02554;
  }
  else {
    if (iVar1 != 0x2d) goto LAB_140b02539;
    if ((*(byte *)(param_2 + 0x52) & 0x40) != 0) goto LAB_140b024ff;
LAB_140b02554:
    if (((*(ushort *)(param_2 + 0x52) & 0x1000) == 0) &&
       (((puVar8[1] != 0x7e && (puVar8[1] != 0x46)) || ((*(ushort *)(param_2 + 0x52) & 0x40) == 0)))
       ) goto LAB_140b02578;
  }
  if ((*(uint *)(param_1 + 400) & 0x200) == 0) {
    iVar1 = puVar8[1];
    bVar2 = false;
    if ((iVar1 == 0x10) || ((*(ushort *)(param_2 + 0x52) & 0x1000) != 0)) {
      bVar2 = true;
    }
    if (*(float *)(param_1 + 0x1d4) - *(float *)(param_1 + 0x1e0) * 0.5 <= 0.0) {
      fVar11 = -(DAT_14235cb80 - DAT_14235cb8c * 0.5) * 0.0625;
    }
    else if (*param_4 < 0.0) {
      fVar11 = *param_4 * -1.0;
    }
    else {
      fVar11 = -(DAT_14235cb80 - DAT_14235cb8c * 0.5);
    }
    *param_4 = fVar11;
    *(undefined1 *)(param_1 + 0xe0) = 0;
    if (bVar2) {
      FUN_140afd0c0(param_1);
    }
    else if (iVar1 == 0x88) {
      FUN_140afafe0();
    }
    else {
      uStack_80 = 0x772e6863;
      uStack_7c = 0x7661;
      uStack_7a = 0;
      uStack_78 = 0xe;
      uStack_70 = 0xf;
      uStack_88 = 0x756f2f6f69647561;
      FUN_140b05ec0(param_1,&uStack_88);
      if (*(longlong *)(param_1 + 0x128) == 0) {
        *(uint *)(param_1 + 0x13c) = *(uint *)(param_1 + 0x13c) | 0x10000;
      }
      FUN_1409b8f00(param_1 + 0x368,1);
    }
    fVar11 = *param_3;
    if (fVar11 == 0.0) {
      if (*(char *)(param_1 + 0x61) == '\0') {
        fVar11 = 1.0;
        *param_3 = 1.0;
      }
      else {
        *param_3 = -1.0;
        fVar11 = -1.0;
      }
    }
    fVar9 = DAT_14235cb70 - DAT_14235cb7c * 0.5;
    if (fVar11 < 0.0) {
      fVar10 = -fVar9;
      if (fVar11 <= -fVar9) {
        fVar10 = fVar11;
      }
    }
    else {
      fVar10 = fVar9;
      if (fVar9 <= fVar11) {
        fVar10 = fVar11;
      }
    }
    *param_3 = fVar10;
    *(undefined1 *)(param_1 + 0x139) = 1;
    if (*(float *)(param_1 + 0x3720) - *(float *)(param_1 + 0x372c) * 0.5 == 0.0) {
      return 0;
    }
    FUN_140b106c0(param_1);
    return 0;
  }
LAB_140b02578:
  iVar1 = puVar8[1];
  if (iVar1 == 0x18) {
    FUN_140af39c0(param_1,param_2,param_3,param_4);
    return 0;
  }
  if ((((iVar1 == 7) || (iVar1 == 0x6c)) ||
      ((sVar4 = FUN_140c6d720(param_2), sVar4 == 0xdaa && ((*(byte *)(param_2 + 0x52) & 0x40) != 0))
      )) && ((0.0 < *(float *)(param_1 + 0x1d4) - *(float *)(param_1 + 0x1e0) * 0.5 &&
             (0.0 <= *param_4)))) {
    lVar5 = FUN_140b20110(param_1,&uStack_88);
    lVar6 = FUN_140c6e4f0(param_2,auStackX_8);
    if (*(float *)(lVar5 + 0xc) <= *(float *)(lVar6 + 4)) {
      *param_4 = -(_DAT_14235cb90 - _DAT_14235cb9c * 0.5);
      if (puVar8[1] == 0x6c) {
        *(undefined1 *)(param_1 + 0x3708) = 1;
        fVar11 = *(float *)(param_1 + 0x288c) / (DAT_14235cad0 - DAT_14235cadc * 0.5);
        fVar11 = fVar11 * fVar11;
        *(float *)(param_1 + 0x370c) = fVar11;
        fVar11 = fVar11 * 1.5 * *param_4;
        *param_4 = fVar11;
        if (-531.25 < fVar11) {
          *param_4 = -531.25;
          fVar11 = -531.25;
        }
        if ((*(char *)(param_1 + 0x138) != '\0') && (fVar11 < -10000.0)) {
          *param_4 = -10000.0;
        }
      }
      FUN_140b03240(param_1,*puVar8,*(undefined1 *)(param_2 + 0x54),*(undefined1 *)(param_2 + 0x55))
      ;
      *(undefined1 *)(param_1 + 0xe0) = 0;
      if (*(char *)(param_1 + 0x2988) == '\a') {
        *(undefined1 *)(param_1 + 0x2988) = 0;
      }
      sVar4 = FUN_140c6d720(param_2);
      if (sVar4 == 0xdaa) {
        FUN_140c734c0(param_2,0x40);
        uVar7 = FUN_140b3c030();
        FUN_140b571c0(uVar7,param_2);
      }
      return 0;
    }
  }
  return 1;
}
