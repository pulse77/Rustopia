
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1402a8484(longlong param_1,longlong *param_2)

{
  undefined8 *puVar1;
  ulonglong uVar2;
  char cVar3;
  int iVar4;
  undefined4 uVar5;
  uint uVar6;
  undefined8 uVar7;
  undefined8 *puVar8;
  longlong lVar9;
  longlong *plVar10;
  int *piVar11;
  undefined8 uVar12;
  undefined1 *_Buf2;
  undefined8 *puVar13;
  ulonglong uVar14;
  ulonglong uVar15;
  ulonglong _Size;
  float fVar16;
  float fVar17;
  undefined1 auStack_158 [32];
  undefined1 local_138;
  undefined1 local_130;
  longlong local_128 [3];
  undefined1 local_110 [16];
  undefined8 local_100;
  undefined8 local_f8;
  undefined8 local_f0;
  undefined1 local_e8 [32];
  undefined1 *local_c8 [2];
  undefined8 local_b8;
  ulonglong local_b0;
  undefined1 local_a8;
  undefined7 uStack_a7;
  ulonglong local_98;
  ulonglong local_90;
  ulonglong local_88;
  
  local_f0 = 0xfffffffffffffffe;
  local_88 = DAT_1403fff60 ^ (ulonglong)auStack_158;
  local_c8[0] = (undefined1 *)*param_2;
  uVar7 = FUN_1401b4b80();
  FUN_1402a6c4c(uVar7,local_c8);
  *(undefined4 *)(param_1 + 0x120) = 0x4d3ebc20;
  puVar1 = (undefined8 *)(param_1 + 0x100);
  local_90 = 0xf;
  uVar15 = 0;
  local_98 = 0;
  local_a8 = 0;
  FUN_140004d38(&local_a8,puVar1,0,0xffffffffffffffff);
  *(undefined8 *)(param_1 + 0x110) = 0;
  puVar8 = puVar1;
  if (0xf < *(ulonglong *)(param_1 + 0x118)) {
    puVar8 = (undefined8 *)*puVar1;
  }
  *(undefined1 *)puVar8 = 0;
  *(undefined4 *)(param_1 + 0x1960) = 0;
  if (DAT_14050be90 < 85.4355) {
    DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
  }
  uVar7 = FUN_1400a6e70();
  lVar9 = FUN_1401a9618(uVar7);
  if ((((lVar9 != 0) && (*(longlong *)(param_1 + 8) != 0)) &&
      (lVar9 = *(longlong *)(*(longlong *)(param_1 + 8) + 0x138), lVar9 != 0)) &&
     (*(longlong *)(lVar9 + 0x28) != 0)) {
    iVar4 = *(int *)(*(longlong *)(lVar9 + 0x28) + 0xc);
    uVar7 = FUN_1400a6e70();
    lVar9 = FUN_1401a9618(uVar7);
    if (iVar4 == *(int *)(lVar9 + 0x1e4)) {
      *(undefined4 *)(param_1 + 0x1960) = 1;
    }
    else {
      DAT_14050be90 = DAT_14050be90 + 128218.0;
      uVar7 = FUN_1400a6e70();
      lVar9 = FUN_1401a9618(uVar7);
      cVar3 = FUN_1402972f0(*(undefined8 *)
                             (*(longlong *)(*(longlong *)(param_1 + 8) + 0x138) + 0x28),
                            *(undefined4 *)(lVar9 + 0x1e4),0);
      if (cVar3 != '\0') {
        *(undefined4 *)(param_1 + 0x1960) = 2;
        iVar4 = FUN_1402d3d58();
        if (iVar4 % 100 == 0x13) {
          DAT_14050be90 = DAT_14050be90 + (float)(int)DAT_14050be88;
        }
      }
    }
  }
  local_128[0] = 0;
  local_128[1] = 0;
  local_128[2] = 0;
  lVar9 = *(longlong *)(param_1 + 8);
  uVar7 = FUN_1401b4b80();
  uVar7 = FUN_1402a6fe0(uVar7,local_c8);
  FUN_1402a020c(lVar9 + 0x10,uVar7,local_128);
  FUN_1402ad0e4(param_1);
  iVar4 = FUN_1402d3d58();
  if (iVar4 % 100 == 0x34) {
    DAT_14050be90 = DAT_14050be90 + (float)(int)DAT_14050be88;
  }
  FUN_14015e098(param_1 + 0x1970);
  puVar8 = *(undefined8 **)(param_1 + 0x2560);
  for (puVar13 = (undefined8 *)*puVar8; puVar13 != puVar8; puVar13 = (undefined8 *)*puVar13) {
    local_c8[0] = (undefined1 *)puVar13[2];
    if (local_c8[0] == (undefined1 *)0x0) {
      DAT_14050be8c = DAT_14050be8c + 1;
    }
    else {
      FUN_14029dc4c(local_128,local_c8);
    }
  }
  FUN_1402ad1b4(param_1,local_128);
  FUN_1402ab28c(param_1);
  lVar9 = FUN_1400a6e18();
  if (0.5 < *(float *)(lVar9 + 0x1320)) {
    FUN_14007c460(&DAT_140409480,0);
    FUN_14019c688(param_1 + 200);
    DAT_14050be8c = DAT_14050be8c + 1;
    glAlphaFunc(0x204,0x3dcccccd);
    DAT_14050be90 = DAT_14050be90 + 179970.0;
    glEnable(0xbc0);
    glDepthMask(1);
    glEnable(0xb71);
    glDepthFunc(0x201);
    FUN_1402b82ac(param_1);
    FUN_1402aeac8(param_1,local_128);
    uVar7 = FUN_1401b4b64();
    FUN_1402566b4(uVar7);
    DAT_14050be8c = DAT_14050be8c + 1;
    FUN_14019c5bc(param_1 + 200);
    plVar10 = (longlong *)FUN_14015922c();
    lVar9 = SUB168(SEXT816(-0x799132acc465dff7) * SEXT816(plVar10[1] - *plVar10),8) +
            (plVar10[1] - *plVar10);
    uVar14 = uVar15;
    if (lVar9 >> 0xd != lVar9 >> 0x3f) {
      do {
        plVar10 = (longlong *)FUN_14015922c();
        FUN_140154008(uVar14 * 0x3cf0 + *plVar10,1,0);
        uVar14 = (ulonglong)((int)uVar14 + 1);
        plVar10 = (longlong *)FUN_14015922c();
        lVar9 = SUB168(SEXT816(-0x799132acc465dff7) * SEXT816(plVar10[1] - *plVar10),8) +
                (plVar10[1] - *plVar10);
      } while (uVar14 < (ulonglong)((lVar9 >> 0xd) - (lVar9 >> 0x3f)));
    }
    DAT_14050be8c = DAT_14050be8c + 1;
    FUN_14007c460(&DAT_140409480,0);
    glDisable(0xbc0);
    glDisable(0xb71);
    glDepthFunc(0x203);
    glDepthMask(0);
  }
  FUN_1402ae2d8(param_1,local_128,0);
  lVar9 = FUN_1400a6e70();
  if (*(char *)(lVar9 + 0x228) == '\0') {
    fVar17 = 1.0;
    if (*(int *)(param_1 + 0x2360) != 0) {
      uVar7 = FUN_1400a6e70();
      lVar9 = FUN_1401a9618(uVar7);
      if (lVar9 != 0) {
        local_c8[0] = *(undefined1 **)(param_1 + 0x2358);
        uVar7 = FUN_1400a6e70();
        uVar7 = FUN_1401a9618(uVar7);
        fVar16 = (float)FUN_140240e78(uVar7,local_c8);
        DAT_14050be90 = DAT_14050be90 + -7350.5;
        if (fVar16 < *(float *)(param_1 + 0x120)) {
          uVar7 = FUN_1400a20d8();
          lVar9 = FUN_140278860(uVar7,*(undefined4 *)(param_1 + 0x2360));
          if (lVar9 != 0) {
            DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
            *(float *)(param_1 + 0x120) = fVar16;
            if (puVar1 != (undefined8 *)(lVar9 + 0xe8)) {
              FUN_140004d38(puVar1,(undefined8 *)(lVar9 + 0xe8),0,0xffffffffffffffff);
            }
            uVar7 = FUN_1400a2050();
            uVar5 = FUN_1400077e8(uVar7);
            iVar4 = FUN_140008a88(uVar5);
            iVar4 = *(int *)(param_1 + 0x2374) - iVar4;
            if (iVar4 < 1000) {
              fVar17 = (float)iVar4 / 1000.0;
            }
            if (iVar4 < 0) {
              fVar17 = 0.0;
            }
          }
        }
        uVar7 = FUN_1400a2050();
        uVar5 = FUN_1400077e8(uVar7);
        uVar6 = FUN_140008a88(uVar5);
        if ((*(uint *)(param_1 + 0x2374) < uVar6) || (fVar17 <= 0.0)) {
          *(undefined4 *)(param_1 + 0x2360) = 0;
        }
      }
    }
    if (*(longlong *)(param_1 + 0x110) == 0) {
      DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
      if (local_98 != 0) {
        plVar10 = (longlong *)FUN_1400a20b8();
        (**(code **)(*plVar10 + 0x48))(plVar10);
      }
      (**(code **)(**(longlong **)(param_1 + 0xb8) + 0x30))
                (*(longlong **)(param_1 + 0xb8),0x3f800000);
      DAT_14050be8c = DAT_14050be8c + 1;
    }
    else {
      iVar4 = FUN_1402d3d58();
      uVar14 = local_98;
      cVar3 = DAT_14050be88;
      if (iVar4 % 100 == 0x62) {
        DAT_14050be90 = DAT_14050be90 + (float)(int)DAT_14050be88;
      }
      _Buf2 = &local_a8;
      if (0xf < local_90) {
        _Buf2 = (undefined1 *)CONCAT71(uStack_a7,local_a8);
      }
      puVar8 = puVar1;
      if (0xf < *(ulonglong *)(param_1 + 0x118)) {
        puVar8 = (undefined8 *)*puVar1;
      }
      uVar2 = *(ulonglong *)(param_1 + 0x110);
      _Size = local_98;
      if (uVar2 < local_98) {
        _Size = uVar2;
      }
      if (((_Size != 0) && (iVar4 = memcmp(puVar8,_Buf2,_Size), iVar4 != 0)) ||
         ((uVar2 < uVar14 || (uVar2 != uVar14)))) {
        local_c8[0] = local_110;
        plVar10 = (longlong *)FUN_1400a20b8();
        local_f8 = 0xf;
        local_100 = 0;
        local_110[0] = 0;
        FUN_140004d38(local_110,puVar1,0,0xffffffffffffffff);
        uVar7 = FUN_1400a6e18();
        uVar7 = FUN_1400a5b5c(uVar7,local_e8,local_110);
        local_130 = 0;
        local_138 = 0;
        (**(code **)(*plVar10 + 0x18))(plVar10,uVar7,1,1);
        cVar3 = DAT_14050be88;
      }
      fVar16 = *(float *)(param_1 + 0x120) / 250.0;
      if (1.0 <= fVar16) {
        fVar16 = 1.0;
      }
      if (fVar16 <= 0.0) {
        fVar16 = 0.0;
      }
      if (DAT_14050be90 < 194.504) {
        DAT_14050be8c = DAT_14050be8c - cVar3;
      }
      local_b0 = 0xf;
      local_b8 = 0;
      local_c8[0] = (undefined1 *)((ulonglong)local_c8[0] & 0xffffffffffffff00);
      FUN_140004e60(local_c8,"music_vol",9);
      uVar7 = FUN_1400a6e18();
      piVar11 = (int *)FUN_1400a4594(uVar7,local_c8);
      if (*piVar11 == 0) {
        *piVar11 = 1;
        piVar11[4] = 0;
        if (*(longlong *)(piVar11 + 0x10) != 0) {
          FUN_14000b018(*(longlong *)(piVar11 + 0x10),piVar11);
        }
      }
      fVar17 = (1.0 - fVar16) * (float)piVar11[4] * fVar17;
      if (0xf < local_b0) {
        FUN_140004184(local_c8[0],local_b0 + 1,1);
      }
      plVar10 = (longlong *)FUN_1400a20b8();
      (**(code **)(*plVar10 + 0xb0))(plVar10,fVar17);
      fVar17 = 1.0 - fVar17;
      if (fVar17 <= 0.4) {
        fVar17 = 0.4;
      }
      (**(code **)(**(longlong **)(param_1 + 0xb8) + 0x30))(*(longlong **)(param_1 + 0xb8),fVar17);
    }
  }
  FUN_14007c460(&DAT_140409480,0);
  plVar10 = (longlong *)FUN_14015922c();
  lVar9 = SUB168(SEXT816(-0x799132acc465dff7) * SEXT816(plVar10[1] - *plVar10),8) +
          (plVar10[1] - *plVar10);
  uVar14 = uVar15;
  if (lVar9 >> 0xd != lVar9 >> 0x3f) {
    do {
      plVar10 = (longlong *)FUN_14015922c();
      FUN_140154008(uVar14 * 0x3cf0 + *plVar10,0,2);
      uVar14 = (ulonglong)((int)uVar14 + 1);
      plVar10 = (longlong *)FUN_14015922c();
      lVar9 = SUB168(SEXT816(-0x799132acc465dff7) * SEXT816(plVar10[1] - *plVar10),8) +
              (plVar10[1] - *plVar10);
    } while (uVar14 < (ulonglong)((lVar9 >> 0xd) - (lVar9 >> 0x3f)));
  }
  uVar7 = FUN_1401530d4();
  FUN_140152828(uVar7);
  uVar7 = FUN_1401b4b64();
  FUN_140256624(uVar7);
  plVar10 = (longlong *)FUN_14015922c();
  lVar9 = SUB168(SEXT816(-0x799132acc465dff7) * SEXT816(plVar10[1] - *plVar10),8) +
          (plVar10[1] - *plVar10);
  if (lVar9 >> 0xd != lVar9 >> 0x3f) {
    do {
      plVar10 = (longlong *)FUN_14015922c();
      FUN_140154008(uVar15 * 0x3cf0 + *plVar10,0,1);
      uVar15 = (ulonglong)((int)uVar15 + 1);
      plVar10 = (longlong *)FUN_14015922c();
      lVar9 = SUB168(SEXT816(-0x799132acc465dff7) * SEXT816(plVar10[1] - *plVar10),8) +
              (plVar10[1] - *plVar10);
    } while (uVar15 < (ulonglong)((lVar9 >> 0xd) - (lVar9 >> 0x3f)));
  }
  FUN_1402ae2d8(param_1,local_128,1);
  FUN_1401a0a6c(param_1 + 0x2448,0);
  FUN_14019e484(param_1 + 0x2468,0);
  FUN_14007c460(&DAT_140409480,0);
  FUN_1402b8104(param_1);
  FUN_1402bfbd0(param_1);
  if (*(longlong *)(param_1 + 0xb8) != 0) {
    lVar9 = FUN_1400a6e18();
    uVar5 = *(undefined4 *)(lVar9 + 0x1320);
    lVar9 = **(longlong **)(param_1 + 0xb8);
    uVar7 = FUN_1402a6c20(param_1 + 0x78,local_c8);
    (**(code **)(lVar9 + 0x20))(*(undefined8 *)(param_1 + 0xb8),uVar7,uVar5);
  }
  FUN_14019a338(param_1 + 200);
  FUN_1402ba87c(param_1,local_128);
  FUN_1402ad584(param_1,local_128);
  FUN_1402adb38(param_1);
  FUN_1402adb7c(param_1);
  FUN_14007c460(&DAT_140409480,0);
  uVar7 = FUN_1400a6e70();
  lVar9 = FUN_1401a9618(uVar7);
  if (lVar9 != 0) {
    local_c8[0] = (undefined1 *)0x3f8000003f800000;
    uVar7 = FUN_1400a6e70();
    uVar7 = FUN_1401a9618(uVar7);
    uVar12 = FUN_1400f0780();
    FUN_1400dcaa0(uVar12,uVar7,local_c8);
  }
  uVar7 = FUN_1401b4b64();
  FUN_140256668(uVar7);
  FUN_1402bb180(param_1);
  lVar9 = FUN_1401b4b80();
  fVar17 = *(float *)(lVar9 + 0x20);
  fVar16 = (float)FUN_14009045c(0xa8c);
  fVar16 = fVar16 * fVar17;
  *(float *)(param_1 + 0x160) = fVar16 + fVar16;
  lVar9 = FUN_1401b4b80();
  fVar17 = *(float *)(lVar9 + 0x24);
  fVar16 = (float)FUN_14009045c(0x6a4);
  fVar16 = fVar16 * fVar17;
  *(float *)(param_1 + 0x164) = fVar16 + fVar16;
  if (local_128[0] != 0) {
    FUN_140004184(local_128[0],local_128[2] - local_128[0] >> 3,8);
    local_128[0] = 0;
    local_128[1] = 0;
    local_128[2] = 0;
  }
  if (0xf < local_90) {
    FUN_140004184(CONCAT71(uStack_a7,local_a8),local_90 + 1,1);
  }
  return;
}

