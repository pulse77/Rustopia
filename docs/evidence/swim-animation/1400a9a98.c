
void FUN_1400a9a98(longlong param_1,longlong *param_2)

{
  float fVar1;
  float fVar2;
  byte bVar3;
  char cVar4;
  undefined1 uVar5;
  ushort uVar6;
  undefined2 uVar7;
  short sVar8;
  int iVar9;
  undefined4 uVar10;
  uint uVar11;
  undefined8 uVar12;
  undefined8 *puVar13;
  longlong lVar14;
  undefined1 *puVar15;
  float fVar16;
  float fVar17;
  undefined4 local_res8;
  undefined4 local_resc;
  undefined1 local_38 [48];
  
  if (*(char *)(param_1 + 0x1294) != '\x06') {
    uVar12 = FUN_1402461bc(param_2);
    DAT_14040a878 = DAT_14040a878 + 101550.0;
    local_res8 = 0;
    local_resc = 0;
    cVar4 = FUN_1400aa268(uVar12,*(undefined4 *)((longlong)param_2 + 0x1e4),&local_res8);
    if (cVar4 == '\0') {
      lVar14 = FUN_1402461bc(param_2);
      if ((lVar14 == 0) || (lVar14 = FUN_1402461bc(param_2), *(short *)(lVar14 + 6) != 0x750)) {
        uVar11 = *(uint *)(param_1 + 0x1228);
        if ((uVar11 >> 0x1d & 1) == 0) {
          if ((uVar11 >> 10 & 1) == 0) {
            if ((uVar11 >> 0xd & 1) == 0) {
              lVar14 = FUN_140246ce0(param_2);
              if (*(short *)(lVar14 + 10) == 0x2132) {
                DAT_14040a878 = DAT_14040a878 + 42997.1;
                *(undefined4 *)(param_1 + 0x1334) = 0x3fa00000;
              }
              else {
                iVar9 = FUN_1402d3d58();
                if (iVar9 % 100 == 0xd) {
                  DAT_14040a878 = DAT_14040a878 + (float)(int)DAT_14040a870;
                }
                *(undefined4 *)(param_1 + 0x1334) = 0x3f800000;
              }
              *(undefined4 *)(param_1 + 0x1338) = 0x3f800000;
            }
            else {
              *(undefined4 *)(param_1 + 0x1338) = 0x3fa00000;
              *(undefined4 *)(param_1 + 0x1334) = 0x3fa00000;
            }
          }
          else {
            *(undefined4 *)(param_1 + 0x1338) = 0x3f000000;
            *(undefined4 *)(param_1 + 0x1334) = 0x3f000000;
          }
        }
        else {
          *(undefined4 *)(param_1 + 0x1334) = 0x3fc00000;
          *(undefined4 *)(param_1 + 0x1338) = 0x3f400000;
          DAT_14040a878 = DAT_14040a878 + 9.0;
        }
      }
      else {
        lVar14 = FUN_1402461bc();
        if ((*(byte *)(lVar14 + 10) & 1) == 0) {
          *(undefined4 *)(param_1 + 0x1334) = 0x3fc00000;
          *(undefined4 *)(param_1 + 0x1338) = 0x3f400000;
        }
        else {
          *(undefined4 *)(param_1 + 0x1334) = 0x3f400000;
          *(undefined4 *)(param_1 + 0x1338) = 0x3fc00000;
        }
      }
    }
    else {
      DAT_14040a878 = DAT_14040a878 + 2.0;
      *(undefined4 *)(param_1 + 0x1334) = local_res8;
      *(undefined4 *)(param_1 + 0x1338) = local_resc;
      DAT_14040a878 = DAT_14040a878 + 8.0;
    }
  }
  *(undefined4 *)(param_1 + 0x1220) = *(undefined4 *)((longlong)param_2 + 0x23c);
  *(int *)(param_1 + 0x1218) = (int)param_2[0x48];
  DAT_14040a878 = DAT_14040a878 + 7.0;
  iVar9 = *(int *)(param_1 + 0x1218);
  if (*(int *)(param_1 + 0x1218) == 0) {
    iVar9 = -1;
  }
  *(int *)(param_1 + 0x1218) = iVar9;
  iVar9 = *(int *)((longlong)param_2 + 0x244);
  if (iVar9 == 0) {
    iVar9 = 0xff;
  }
  *(int *)(param_1 + 0x121c) = iVar9;
  *(undefined1 *)(param_1 + 0x1354) = *(undefined1 *)((longlong)param_2 + 0x31d);
  *(int *)(param_1 + 0x1214) = (int)param_2[0x2c];
  uVar10 = FUN_14025ca5c(param_2 + 0x73);
  *(undefined4 *)(param_1 + 0x1210) = uVar10;
  uVar10 = FUN_14025ca68(param_2 + 0x73);
  FUN_14028b888(param_1 + 0x1728,uVar10);
  uVar5 = FUN_14024676c(param_2);
  *(undefined1 *)(param_1 + 0x125e) = uVar5;
  *(int *)(param_1 + 0x15d8) = (int)param_2[9];
  *(longlong **)(param_1 + 0x15d0) = param_2;
  uVar10 = FUN_1402459ac(param_2);
  puVar15 = local_38;
  *(undefined4 *)(param_1 + 0x1358) = uVar10;
  puVar13 = (undefined8 *)FUN_140255c84(param_2,puVar15);
  uVar12 = puVar13[1];
  *(undefined8 *)(param_1 + 0x1240) = *puVar13;
  *(undefined8 *)(param_1 + 0x1248) = uVar12;
  bVar3 = *(byte *)((longlong)param_2 + 0x131);
  *(byte *)(param_1 + 0x1265) = bVar3;
  *(undefined4 *)(param_1 + 0x1284) = *(undefined4 *)((longlong)param_2 + 0x24c);
  fVar17 = (*(float *)(param_1 + 0x1248) + *(float *)(param_1 + 0x1240)) * 0.5;
  *(float *)(param_1 + 0x1230) = fVar17;
  *(float *)(param_1 + 0x1234) = *(float *)(param_1 + 0x124c);
  *(float *)(param_1 + 0x1308) =
       (*(float *)(param_1 + 0x124c) - 12.0) + *(float *)(param_1 + 0x1254);
  *(float *)(param_1 + 0x1304) =
       (float)((uint)bVar3 * 0xe) + (fVar17 - 7.0) + *(float *)(param_1 + 0x1250);
  fVar17 = *(float *)(param_2 + 0x35);
  fVar1 = *(float *)((longlong)param_2 + 0x19c);
  *(float *)(param_1 + 0x1238) =
       *(float *)((longlong)param_2 + 0x18c) - *(float *)(param_2 + 0x33) * 0.5;
  *(float *)(param_1 + 0x123c) = fVar1 - fVar17 * 0.5;
  FUN_14008d5dc();
  FUN_14008d5dc(param_1 + 0x123c);
  *(int *)(param_1 + 0x1224) = (int)param_2[0x46];
  *(undefined4 *)(param_1 + 0x1228) = *(undefined4 *)((longlong)param_2 + 0x234);
  uVar10 = FUN_140246e6c(param_2);
  *(undefined4 *)(param_1 + 0x122c) = uVar10;
  *(undefined1 *)(param_1 + 0x1263) = *(undefined1 *)((longlong)param_2 + 0x187);
  *(char *)(param_1 + 0x1264) = (char)param_2[0x31];
  *(undefined1 *)(param_1 + 0x1260) = *(undefined1 *)((longlong)param_2 + 0x185);
  *(undefined1 *)(param_1 + 0x1262) = *(undefined1 *)((longlong)param_2 + 0x186);
  uVar5 = (**(code **)(*param_2 + 0x38))(param_2);
  *(undefined1 *)(param_1 + 0x125f) = uVar5;
  *(undefined1 *)(param_1 + 0x1261) = *(undefined1 *)((longlong)param_2 + 0x249);
  lVar14 = FUN_1400b91e0(param_1);
  if (lVar14 == 0) {
    *(undefined4 *)(param_1 + 0x1258) = 0;
  }
  else {
    uVar6 = FUN_140292ca0(lVar14);
    *(uint *)(param_1 + 0x1258) = (uint)uVar6;
    if ((*(char *)(param_1 + 0x1294) == '\t') &&
       ((((iVar9 = *(int *)(param_1 + 0x1258), iVar9 == 0x118 || (iVar9 == 0x4e8)) ||
         (iVar9 == 0x1810)) || (iVar9 == 0x191a)))) {
      puVar15 = (undefined1 *)
                (CONCAT71((int7)((ulonglong)puVar15 >> 8),*(byte *)(lVar14 + 8) >> 5) &
                0xffffffffffffff01);
      FUN_1400aad10(param_1,puVar15,1);
    }
    if (*(char *)(param_1 + 0x130d) != '\0') {
      uVar7 = FUN_140292ca0(lVar14);
      cVar4 = FUN_14027ba8c(uVar7);
      if (cVar4 == '\0') {
        DAT_14040a874 = DAT_14040a874 + 0x4d;
        *(undefined1 *)(param_1 + 0x130d) = 0;
      }
      else {
        FUN_1400aad10(param_1,CONCAT71((int7)((ulonglong)puVar15 >> 8),*(byte *)(lVar14 + 8) >> 5) &
                              0xffffffffffffff01,1);
        fVar17 = *(float *)(lVar14 + 0x24);
        fVar1 = *(float *)(lVar14 + 0x1c);
        fVar2 = *(float *)(lVar14 + 0x1c);
        fVar16 = floorf((*(float *)(lVar14 + 0x20) - *(float *)(lVar14 + 0x18)) * 0.5 +
                        (float)(int)((*(float *)(lVar14 + 0x20) + *(float *)(lVar14 + 0x18)) * 0.5 *
                                    0.03125) * 32.0);
        fVar16 = (fVar16 + 10.0) - (float)((uint)*(byte *)(param_1 + 0x1265) << 3);
        fVar17 = floorf((float)(int)((fVar17 + fVar1) * 0.5 * 0.03125) * 32.0 +
                        (fVar17 - fVar2) * 0.5);
        fVar17 = (fVar17 - 2.0) + 10.0;
        sVar8 = FUN_140292ca0(lVar14);
        if (sVar8 == 0x28c) {
          if (*(char *)(param_1 + 0x1265) == '\0') {
            fVar16 = fVar16 + -6.0;
          }
          else {
            fVar16 = fVar16 + 6.0;
          }
        }
        else {
          sVar8 = FUN_140292ca0(lVar14);
          if (((sVar8 == 0xda) || (sVar8 = FUN_140292ca0(lVar14), sVar8 == 0x1160)) ||
             (sVar8 = FUN_140292ca0(lVar14), sVar8 == 0x1e3a)) {
            fVar17 = fVar17 + 1.0;
          }
          else {
            sVar8 = FUN_140292ca0(lVar14);
            if (sVar8 == 0x18b4) {
              fVar17 = fVar17 + 6.0;
            }
            else {
              sVar8 = FUN_140292ca0(lVar14);
              if (((sVar8 == 0x1142) || (sVar8 = FUN_140292ca0(lVar14), sVar8 == 0x1812)) ||
                 ((sVar8 = FUN_140292ca0(lVar14), sVar8 == 0x1814 ||
                  (sVar8 = FUN_140292ca0(lVar14), sVar8 == 0x183e)))) {
                fVar17 = fVar17 + 2.0;
              }
            }
          }
        }
        *(float *)(param_1 + 0x1308) = (fVar17 - 12.0) + *(float *)(param_1 + 0x1254);
        *(float *)(param_1 + 0x1304) =
             (float)((uint)*(byte *)(param_1 + 0x1265) * 0xe) + (fVar16 - 7.0) +
             *(float *)(param_1 + 0x1250);
      }
    }
    if ((*(int *)(param_1 + 0x1258) == 0xe6) || (*(int *)(param_1 + 0x1258) == 0x180e)) {
      uVar12 = FUN_1400a2050();
      uVar10 = FUN_1400077e8(uVar12);
      uVar11 = FUN_140008a88(uVar10);
      if ((uVar11 < *(uint *)(lVar14 + 0x3c)) && (*(char *)(param_1 + 0x1294) != '\r')) {
        *(undefined1 *)(param_1 + 0x1294) = 0xd;
        *(undefined1 *)(param_1 + 0x12d1) = 0;
        DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
        *(undefined4 *)(param_1 + 0x129c) = 0;
        *(undefined1 *)(param_1 + 0x12d2) = 0;
        *(undefined4 *)(param_1 + 0x12b8) = 0x3f800000;
        *(undefined4 *)(param_1 + 0x12c0) = 0x3f800000;
      }
    }
    FUN_1400a906c(param_1);
  }
  return;
}

