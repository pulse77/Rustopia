/* Landing on support sets avatar +284h if primary state bit 1 at +230h is set. See ProcessJumpKey
   14024bcd8 and OnJump 140244ee0. */

void FUN_140242268(longlong param_1)

{
  ushort uVar1;
  short sVar2;
  bool bVar3;
  char cVar4;
  undefined1 uVar5;
  int iVar6;
  longlong lVar7;
  undefined8 uVar8;
  int iVar9;
  float fVar10;
  longlong *plVar11;
  undefined4 uVar12;
  float local_88;
  float local_84;
  float local_78;
  float local_74;
  undefined8 local_68;
  undefined8 local_60;
  longlong local_58 [2];
  undefined1 local_48;
  
  iVar9 = 0;
  if (*(longlong *)(param_1 + 0x1c8) == 0) {
    iVar6 = *(int *)(param_1 + 0x324) + -1;
    if (iVar6 < 0) {
      iVar6 = iVar9;
    }
    *(int *)(param_1 + 0x324) = iVar6;
    if ((*(byte *)(param_1 + 0x230) & 1) != 0) {
      lVar7 = FUN_1401b4bb8();
      iVar6 = *(int *)(lVar7 + 0xc);
      lVar7 = FUN_140255c84(param_1,&local_78);
      if ((float)iVar6 * 32.0 - (*(float *)(lVar7 + 0xc) - *(float *)(lVar7 + 4)) <
          *(float *)(param_1 + 0xc)) {
        lVar7 = FUN_1401b4bb8();
        iVar6 = *(int *)(lVar7 + 0xc);
        lVar7 = FUN_140255c84(param_1,&local_78);
        *(float *)(param_1 + 0xc) =
             (float)iVar6 * 32.0 - (*(float *)(lVar7 + 0xc) - *(float *)(lVar7 + 4));
      }
      if (*(char *)(param_1 + 0x248) != '\0') {
        return;
      }
    }
  }
  if (0.0 <= *(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5) {
    local_48 = 0;
    local_60 = 0xf;
    local_68 = 0;
    local_78 = (float)((uint)local_78 & 0xffffff00);
    local_58[0] = 0;
    local_58[1] = 0;
    FUN_140004d38(&local_78,&DAT_1403fec10,0,0xffffffffffffffff);
    plVar11 = local_58;
    cVar4 = FUN_140255e28(param_1,&local_78,*(undefined4 *)(param_1 + 8),
                          *(float *)(param_1 + 0xc) + 1.0,plVar11,*(undefined4 *)(param_1 + 0x1e4),1
                         );
    lVar7 = local_58[0];
    uVar12 = (undefined4)((ulonglong)plVar11 >> 0x20);
    if (cVar4 == '\0') {
      if (*(char *)(param_1 + 0x184) == '\0') {
        iVar6 = *(int *)(param_1 + 0x328) + -1;
        if (iVar6 < 0) {
          iVar6 = iVar9;
        }
        *(int *)(param_1 + 0x328) = iVar6;
        if (DAT_14040b7b0 < 16.6384) {
          DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
        }
      }
      else {
        *(undefined1 *)(param_1 + 0x1e8) = 1;
      }
      *(undefined1 *)(param_1 + 0x184) = 0;
      DAT_14040b7ac = DAT_14040b7ac + 0x62;
      return;
    }
    if (local_58[0] == 0) {
      return;
    }
    if (*(int *)(local_58[0] + 0x14) == 2) {
      if ((float)((int)*(float *)(param_1 + 0x14) + (int)*(float *)(param_1 + 0xc)) !=
          *(float *)(local_58[0] + 0x1c)) goto LAB_140242364;
      DAT_14040b7ac = DAT_14040b7ac + 0x37;
      if ((*(byte *)(param_1 + 0x230) & 1) == 0) {
        fVar10 = floorf(*(float *)(param_1 + 0xc));
        *(float *)(param_1 + 0xc) = fVar10;
      }
    }
    if (*(int *)(lVar7 + 0x14) != 7) {
      uVar1 = *(ushort *)(lVar7 + 4);
      lVar7 = FUN_1400a20d8();
      if (*(int *)((ulonglong)uVar1 * 0x378 + 4 + *(longlong *)(lVar7 + 8)) == 6) {
        if (*(longlong *)(param_1 + 0x1c8) == 0) {
          DAT_14040b7b0 = DAT_14040b7b0 + 130494.0;
          if (((*(uint *)(param_1 + 0x230) & 0xc01) == 0) && (*(int *)(param_1 + 0x1e0) == 0)) {
            if ((((ABS(*(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5) < 140.0) &&
                 (ABS(*(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5) < 200.0)) &&
                (*(int *)(param_1 + 0x324) = *(int *)(param_1 + 0x324) + 2,
                0x14 < *(int *)(param_1 + 0x324))) &&
               (cVar4 = FUN_1402470e0(param_1), cVar4 != '\0')) {
              local_78 = *(float *)(param_1 + 8);
              local_74 = *(float *)(param_1 + 0xc);
              local_88 = (*(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5) * 2.0;
              local_84 = (*(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5) * 2.0;
              uVar8 = FUN_1400a6e70();
              FUN_1401aa9f8(uVar8,&local_78,&local_88,3,
                            CONCAT44(uVar12,*(undefined4 *)(param_1 + 0x324)));
            }
          }
          else {
            *(undefined8 *)(param_1 + 0x324) = 0;
          }
        }
      }
      else {
        uVar1 = *(ushort *)(local_58[0] + 4);
        lVar7 = FUN_1400a20d8();
        if (((*(int *)((ulonglong)uVar1 * 0x378 + 4 + *(longlong *)(lVar7 + 8)) == 0x10) ||
            (uVar1 = *(ushort *)(local_58[0] + 4), lVar7 = FUN_1400a20d8(),
            *(int *)((ulonglong)uVar1 * 0x378 + 4 + *(longlong *)(lVar7 + 8)) == 0x19)) ||
           ((*(ushort *)(local_58[0] + 8) >> 0xc & 1) != 0)) {
          if (((*(uint *)(param_1 + 0x230) & 0xa01) == 0) && (*(int *)(param_1 + 0x1e0) == 0)) {
            if (((ABS(*(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5) < 140.0) &&
                (ABS(*(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5) < 200.0)) &&
               ((*(int *)(param_1 + 0x328) = *(int *)(param_1 + 0x328) + 2,
                0x19 < *(int *)(param_1 + 0x328) && (cVar4 = FUN_1402470e0(param_1), cVar4 != '\0'))
               )) {
              local_78 = (*(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5) * 2.0;
              local_74 = (*(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5) * 2.0;
              local_88 = *(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5;
              local_84 = *(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5;
              uVar8 = FUN_1400a6e70();
              FUN_1401aa9f8(uVar8,&local_88,&local_78,4,
                            CONCAT44(uVar12,*(undefined4 *)(param_1 + 0x328)));
            }
          }
          else {
            DAT_14040b7ac = DAT_14040b7ac + 0x35;
          }
          if (*(float *)(param_1 + 0x1c18) - *(float *)(param_1 + 0x1c24) * 0.5 != 0.0) {
            FUN_140247794(param_1);
          }
        }
        else {
          iVar6 = *(int *)(param_1 + 0x328) + -1;
          if (iVar6 < 0) {
            iVar6 = iVar9;
          }
          *(int *)(param_1 + 0x328) = iVar6;
        }
      }
      if ((*(short *)(param_1 + 0x33e) != 0x1cf0) ||
         (bVar3 = true, *(short *)(param_1 + 0x33c) != 0x1cf2)) {
        bVar3 = false;
      }
      sVar2 = *(short *)(param_1 + 0x34c);
      uVar1 = *(ushort *)(local_58[0] + 4);
      lVar7 = FUN_1400a20d8();
      if ((((*(int *)((ulonglong)uVar1 * 0x378 + 4 + *(longlong *)(lVar7 + 8)) != 0x1d) &&
           (uVar1 = *(ushort *)(local_58[0] + 4), lVar7 = FUN_1400a20d8(),
           *(int *)((ulonglong)uVar1 * 0x378 + *(longlong *)(lVar7 + 8)) != 0x15e2)) &&
          ((!bVar3 && (sVar2 != 0x20b6)))) || (uVar5 = 1, *(short *)(param_1 + 0x342) == 0x152a)) {
        uVar5 = 0;
      }
      *(undefined1 *)(param_1 + 0x185) = uVar5;
      uVar1 = *(ushort *)(local_58[0] + 4);
      lVar7 = FUN_1400a20d8();
      iVar9 = *(int *)(param_1 + 0x174);
      iVar6 = *(int *)((ulonglong)uVar1 * 0x378 + 4 + *(longlong *)(lVar7 + 8));
      *(undefined1 *)(param_1 + 0x1d9) = 0;
      *(undefined1 *)(param_1 + 0x184) = 1;
      *(bool *)(param_1 + 0x186) = iVar6 == 0x80;
      *(undefined4 *)(param_1 + 0x174) = 0;
      if (iVar9 < *(int *)(param_1 + 0x180)) {
        iVar9 = *(int *)(param_1 + 0x180);
      }
      *(int *)(param_1 + 0x180) = iVar9;
      if ((*(uint *)(param_1 + 0x230) >> 1 & 1) == 0) {
        return;
      }
      DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
      *(undefined1 *)(param_1 + 0x284) = 1;
      return;
    }
  }
LAB_140242364:
  *(undefined1 *)(param_1 + 0x184) = 0;
  return;
}
