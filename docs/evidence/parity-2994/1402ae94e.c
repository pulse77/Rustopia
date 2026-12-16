
void FUN_1402ae2d8(longlong param_1,longlong *param_2,int param_3)

{
  undefined4 uVar1;
  undefined4 uVar2;
  ushort uVar3;
  ushort uVar4;
  undefined4 *puVar5;
  char cVar6;
  short sVar7;
  undefined2 uVar8;
  undefined2 uVar9;
  int iVar10;
  undefined4 uVar11;
  undefined8 uVar12;
  undefined4 *puVar13;
  longlong lVar14;
  float *pfVar15;
  longlong *plVar16;
  byte bVar17;
  longlong *plVar18;
  undefined4 uVar19;
  float fVar20;
  float fVar21;
  float fVar22;
  float local_res8 [2];
  undefined1 local_res10 [8];
  undefined1 local_res20 [8];
  float *in_stack_fffffffffffffe78;
  undefined4 *in_stack_fffffffffffffe80;
  uint in_stack_fffffffffffffe88;
  uint in_stack_fffffffffffffe90;
  float local_138;
  float local_134;
  undefined4 local_128;
  undefined4 local_124;
  undefined4 local_118;
  undefined4 local_114;
  undefined4 local_108;
  undefined4 local_104;
  undefined4 local_f8;
  undefined4 local_f4;
  undefined4 local_e8;
  undefined4 local_e4;
  undefined1 local_d8 [8];
  undefined1 local_d0 [8];
  undefined1 local_c8 [8];
  undefined1 local_c0 [136];
  
  DAT_14050be90 = DAT_14050be90 + 4.0;
  *(undefined1 *)(param_1 + 0x23a8) = 0;
  plVar18 = (longlong *)*param_2;
  if (plVar18 != (longlong *)param_2[1]) {
    do {
      puVar5 = (undefined4 *)*plVar18;
      if (param_3 == 1) {
        DAT_14050be90 = DAT_14050be90 + -13392.2;
        FUN_1402c0848(param_1,puVar5);
        FUN_1402c09ac(param_1,puVar5);
        FUN_1402c0a40(param_1,puVar5);
      }
      local_138 = (float)*(byte *)((longlong)puVar5 + 10) * 32.0;
      local_134 = (float)*(byte *)((longlong)puVar5 + 0xb) * 32.0;
      uVar12 = FUN_1401b4b80();
      puVar13 = (undefined4 *)FUN_1402a6e80(uVar12,local_res10,&local_138);
      uVar1 = *puVar13;
      uVar2 = puVar13[1];
      if (((*(char *)(param_1 + 0x2368) != '\0') && (param_3 == 0)) &&
         (sVar7 = FUN_140292ca0(puVar5), sVar7 == 0xefa)) {
        iVar10 = FUN_14008c41c(2);
        uVar11 = (undefined4)((ulonglong)in_stack_fffffffffffffe78 >> 0x20);
        if (iVar10 != 0) {
          puVar13 = (undefined4 *)FUN_14028f920(puVar5,local_res20);
          uVar19 = FUN_14008c478();
          lVar14 = FUN_14028f920(puVar5,local_d8);
          in_stack_fffffffffffffe90 = 0;
          in_stack_fffffffffffffe88 = 0xbf800000;
          in_stack_fffffffffffffe80 =
               (undefined4 *)((ulonglong)in_stack_fffffffffffffe80 & 0xffffffff00000000);
          in_stack_fffffffffffffe78 = (float *)CONCAT44(uVar11,uVar19);
          FUN_14019a410(param_1 + 200,0xc5,*puVar13,*(undefined4 *)(lVar14 + 4),
                        in_stack_fffffffffffffe78,in_stack_fffffffffffffe80,0xbf800000,0);
        }
      }
      if (*(char *)(param_1 + 0x2370) == '\0') {
LAB_1402ae58d:
        if (param_3 != 0) goto LAB_1402ae66f;
LAB_1402ae596:
        if (((*(short *)((longlong)puVar5 + 6) != 0) || (sVar7 = FUN_140292ca0(puVar5), sVar7 != 0))
           || ((*(ushort *)(puVar5 + 2) >> 0xb & 1) == 0)) {
          uVar3 = *(ushort *)((longlong)puVar5 + 6);
          if ((uVar3 != 0) &&
             (lVar14 = FUN_1400a20d8(),
             (*(ushort *)((ulonglong)uVar3 * 0x378 + 0x72 + *(longlong *)(lVar14 + 8)) >> 0xd & 1)
             != 0)) {
            in_stack_fffffffffffffe90 = in_stack_fffffffffffffe90 & 0xffffff00;
            in_stack_fffffffffffffe88 = CONCAT31((int3)(in_stack_fffffffffffffe88 >> 8),1);
            in_stack_fffffffffffffe78 =
                 (float *)((ulonglong)in_stack_fffffffffffffe78 & 0xffffffff00000000);
            in_stack_fffffffffffffe80 = puVar5;
            local_118 = uVar1;
            local_114 = uVar2;
            FUN_1402aed48(param_1,*(undefined2 *)((longlong)puVar5 + 6),*(undefined2 *)(puVar5 + 4),
                          &local_118,in_stack_fffffffffffffe78,puVar5,in_stack_fffffffffffffe88,
                          in_stack_fffffffffffffe90);
            goto LAB_1402ae66f;
          }
          goto LAB_1402ae870;
        }
        local_128 = uVar1;
        local_124 = uVar2;
        FUN_14019c4ec(param_1 + 200,&local_128,5,5);
        DAT_14050be8c = DAT_14050be8c + ((int)DAT_14050be88 + (int)DAT_14050be90) * -2;
      }
      else {
        if (param_3 == 0) {
          uVar3 = *(ushort *)(puVar5 + 1);
          lVar14 = FUN_1400a20d8();
          if (((*(int *)((ulonglong)uVar3 * 0x378 + 4 + *(longlong *)(lVar14 + 8)) == 0x62) &&
              (*(longlong *)(puVar5 + 10) != 0)) &&
             ((0 < *(int *)(*(longlong *)(puVar5 + 10) + 0x7c) &&
              (iVar10 = FUN_14008c41c(3), iVar10 == 0)))) {
            lVar14 = FUN_14028f920(puVar5,local_d0);
            pfVar15 = (float *)FUN_14028f920(puVar5,local_c8);
            fVar20 = (float)FUN_14008c478();
            fVar22 = *(float *)(lVar14 + 4);
            fVar21 = (float)FUN_14008c478();
            in_stack_fffffffffffffe90 = 0;
            in_stack_fffffffffffffe88 = 0;
            in_stack_fffffffffffffe80 =
                 (undefined4 *)((ulonglong)in_stack_fffffffffffffe80 & 0xffffffff00000000);
            in_stack_fffffffffffffe78 =
                 (float *)((ulonglong)in_stack_fffffffffffffe78 & 0xffffffff00000000);
            FUN_14019a410(param_1 + 200,0xdc,fVar21 + *pfVar15,fVar20 + fVar22,
                          in_stack_fffffffffffffe78,in_stack_fffffffffffffe80,0,0);
            goto LAB_1402ae58d;
          }
          goto LAB_1402ae596;
        }
LAB_1402ae66f:
        if (param_3 == 1) {
          uVar3 = *(ushort *)(puVar5 + 1);
          lVar14 = FUN_1400a20d8();
          if ((*(int *)((ulonglong)uVar3 * 0x378 + 0x58 + *(longlong *)(lVar14 + 8)) != 0x22) &&
             (uVar3 = *(ushort *)(puVar5 + 1), lVar14 = FUN_1400a20d8(),
             *(int *)((ulonglong)uVar3 * 0x378 + 0x58 + *(longlong *)(lVar14 + 8)) != 0x2d)) {
            uVar12 = FUN_1400a6e70();
            lVar14 = FUN_1401a9618(uVar12);
            if ((lVar14 != 0) && (sVar7 = FUN_140292ca0(puVar5), sVar7 == 0x1260)) {
              uVar12 = FUN_1400a6e70();
              lVar14 = FUN_1401a9618(uVar12);
              if (*(char *)(lVar14 + 0x388) != '\0') goto LAB_1402ae750;
            }
            uVar12 = FUN_1400a6e70();
            lVar14 = FUN_1401a9618(uVar12);
            if (lVar14 != 0) {
              uVar12 = FUN_1400a6e70();
              uVar12 = FUN_1401a9618(uVar12);
              cVar6 = FUN_14024719c(uVar12,puVar5);
              if (cVar6 != '\0') goto LAB_1402ae750;
            }
            uVar3 = *(ushort *)(puVar5 + 1);
            lVar14 = FUN_1400a20d8();
            if ((*(int *)((ulonglong)uVar3 * 0x378 + 0x58 + *(longlong *)(lVar14 + 8)) != 0x23) ||
               ((*(byte *)(puVar5 + 2) >> 6 & 1) == 0)) goto LAB_1402ae870;
          }
LAB_1402ae750:
          lVar14 = FUN_1400a6e18();
          if ((0.3 < *(float *)(lVar14 + 0x1320)) &&
             (*(float *)(param_1 + 0x14c) <= 0.0 && *(float *)(param_1 + 0x14c) != 0.0)) {
            for (plVar16 = (longlong *)*param_2; plVar16 != (longlong *)param_2[1];
                plVar16 = plVar16 + 1) {
              if (((undefined4 *)*plVar16 != puVar5) &&
                 (cVar6 = FUN_14027c9d8(*(undefined2 *)(*plVar16 + 6)), cVar6 != '\0')) {
                uVar12 = FUN_1400a2050();
                uVar11 = FUN_1400077e8(uVar12);
                iVar10 = FUN_140008a88(uVar11);
                fVar22 = (float)FUN_140091658(4000,((uint)*(byte *)((longlong)puVar5 + 0xb) +
                                                   (uint)*(byte *)((longlong)puVar5 + 10)) * 100 +
                                                   iVar10);
                in_stack_fffffffffffffe78 = local_res8;
                fVar22 = (fVar22 * 0.25 + 1.0) * 128.0;
                cVar6 = FUN_1402ac938(param_1,puVar5,*plVar16,fVar22,in_stack_fffffffffffffe78);
                if (cVar6 != '\0') {
                  iVar10 = (int)DAT_14050be90;
                  DAT_14050be90 = DAT_14050be90 + 1.0;
                  DAT_14050be8c = DAT_14050be8c - (DAT_14050be88 + iVar10);
                  fVar22 = local_res8[0] / fVar22;
                  fVar20 = *(float *)(*plVar16 + 0x44);
                  if (fVar22 < fVar20) {
                    *(float *)(*plVar16 + 0x44) = fVar20 - 0.2;
                    pfVar15 = (float *)(*plVar16 + 0x44);
                    if (*pfVar15 <= fVar22 && fVar22 != *pfVar15) {
                      *(float *)(*plVar16 + 0x44) = fVar22;
                    }
                  }
                }
              }
            }
          }
        }
LAB_1402ae870:
        uVar3 = *(ushort *)(puVar5 + 1);
        lVar14 = FUN_1400a20d8();
        uVar4 = *(ushort *)(puVar5 + 1);
        bVar17 = (byte)((ushort)*(undefined2 *)
                                 ((ulonglong)uVar3 * 0x378 + 0x72 + *(longlong *)(lVar14 + 8)) >>
                       0xd) & 1;
        lVar14 = FUN_1400a20d8();
        if (*(int *)((ulonglong)uVar4 * 0x378 + 0x58 + *(longlong *)(lVar14 + 8)) == 0x1a) {
          if (param_3 == 1) {
            bVar17 = 1;
            goto LAB_1402ae8b7;
          }
        }
        else {
LAB_1402ae8b7:
          if ((param_3 == 1) && (bVar17 == 0)) goto LAB_1402aea69;
        }
        if ((param_3 != 0) || (bVar17 == 0)) {
          cVar6 = Tile_IsPlantedTree(puVar5);
          if (cVar6 == '\0') {
            sVar7 = FUN_140292ca0(puVar5);
            if (sVar7 != 0) {
              uVar9 = *(undefined2 *)((longlong)puVar5 + 0xe);
              local_108 = uVar1;
              local_104 = uVar2;
              uVar8 = FUN_140292ca0(puVar5);
              in_stack_fffffffffffffe90 =
                   CONCAT31((int3)(in_stack_fffffffffffffe90 >> 8),param_3 == 1);
              in_stack_fffffffffffffe88 = in_stack_fffffffffffffe88 & 0xffffff00;
              in_stack_fffffffffffffe78 =
                   (float *)((ulonglong)in_stack_fffffffffffffe78 & 0xffffffff00000000);
              in_stack_fffffffffffffe80 = puVar5;
              FUN_1402aed48(param_1,uVar8,uVar9,&local_108,in_stack_fffffffffffffe78,puVar5,
                            in_stack_fffffffffffffe88,in_stack_fffffffffffffe90);
            }
          }
          else {
            WorldRenderer_DrawGrowingTree(param_1,puVar5,local_c0);
            DAT_14050be8c = DAT_14050be8c + 0xe;
          }
          fVar22 = (float)FUN_14028ffcc(puVar5);
          DAT_14050be90 = DAT_14050be90 + 8.0;
          if (fVar22 < 1.0) {
            if (DAT_14050be90 < 9.34455) {
              DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
            }
            uVar9 = FUN_140292ca0(puVar5);
            uVar12 = FUN_1400a20d8();
            lVar14 = FUN_140278860(uVar12,uVar9);
            if (*(int *)(lVar14 + 4) != 0x23) {
              if (*(int *)(lVar14 + 0x58) - 9U < 2) {
                DAT_14050be8c = DAT_14050be8c + 1;
              }
              local_f8 = 0;
              local_f4 = 0;
              lVar14 = FUN_1401b4b80();
              local_e8 = *(undefined4 *)(lVar14 + 0x20);
              local_e4 = *(undefined4 *)(lVar14 + 0x24);
              in_stack_fffffffffffffe80 = &local_e8;
              in_stack_fffffffffffffe90 = 0xffffff80;
              in_stack_fffffffffffffe88 = 0;
              in_stack_fffffffffffffe78 =
                   (float *)((ulonglong)in_stack_fffffffffffffe78 & 0xffffffff00000000);
              FUN_1400826b4(*(undefined8 *)(param_1 + 0x10));
            }
          }
        }
      }
LAB_1402aea69:
      plVar18 = plVar18 + 1;
    } while (plVar18 != (longlong *)param_2[1]);
  }
  *(undefined1 *)(param_1 + 0x2368) = 0;
  *(undefined1 *)(param_1 + 0x2370) = 0;
  return;
}

