
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

ulonglong FUN_1402478d4(undefined8 param_1)

{
  undefined4 uVar1;
  uint uVar2;
  bool bVar3;
  char cVar4;
  char cVar5;
  short sVar6;
  int iVar7;
  longlong lVar8;
  undefined8 uVar9;
  longlong lVar10;
  longlong lVar11;
  undefined8 uVar12;
  undefined4 *puVar13;
  undefined8 uVar14;
  longlong lVar15;
  ulonglong uVar16;
  ulonglong uVar17;
  ulonglong uVar18;
  int iVar19;
  float fVar20;
  float fVar21;
  undefined1 auStack_258 [32];
  undefined4 local_238;
  undefined8 *local_230;
  undefined4 local_228;
  int local_220;
  undefined4 local_218;
  undefined4 *local_210;
  undefined1 local_208;
  undefined1 local_200;
  undefined8 local_1f8;
  undefined4 local_1f0;
  undefined4 local_1e8;
  float local_1e4;
  longlong local_1e0;
  longlong lStack_1d8;
  longlong local_1d0;
  float local_1c8;
  float fStack_1c4;
  float fStack_1c0;
  float fStack_1bc;
  undefined8 local_1b8;
  float fStack_1b0;
  float fStack_1ac;
  int local_1a0;
  longlong local_198;
  longlong lStack_190;
  longlong local_188;
  undefined4 local_180;
  float local_17c;
  undefined4 local_170;
  undefined4 local_16c;
  undefined4 local_160;
  float local_15c;
  undefined4 local_150;
  undefined4 local_14c;
  undefined4 local_140;
  float local_13c;
  undefined4 local_130;
  undefined4 local_12c;
  undefined4 local_120;
  float local_11c;
  undefined4 local_110;
  undefined4 local_10c;
  undefined4 local_100;
  float local_fc;
  undefined4 local_f0;
  undefined4 local_ec;
  undefined1 local_e0 [16];
  undefined8 local_d0;
  undefined8 local_c8;
  undefined8 local_c0;
  undefined1 local_b8 [8];
  undefined1 *local_b0;
  undefined1 local_a8;
  undefined7 uStack_a7;
  undefined8 local_98;
  ulonglong local_90;
  ulonglong local_88;
  
  local_c0 = 0xfffffffffffffffe;
  local_88 = DAT_1403fff60 ^ (ulonglong)auStack_258;
  lVar8 = FUN_1400a6e70();
  iVar19 = *(int *)(lVar8 + 0x1f0);
  lVar8 = FUN_1400a20d8();
  lVar8 = (longlong)iVar19 * 0x378 + *(longlong *)(lVar8 + 8);
  uVar9 = FUN_1400a6e70();
  cVar4 = FUN_1401ab66c(uVar9,lVar8);
  iVar19 = *(int *)(lVar8 + 4);
  local_1a0 = iVar19;
  iVar7 = FUN_1402d3d58();
  uVar16 = (longlong)iVar7 * 0x51eb851f & 0xffffffff;
  if (iVar7 % 100 == 0x4d) {
    uVar16 = (ulonglong)(uint)(int)DAT_14040b7a8;
    DAT_14040b7b0 = DAT_14040b7b0 + (float)(int)DAT_14040b7a8;
  }
  if (((*(int *)(lVar8 + 4) != 0x14) && (*(int *)(lVar8 + 4) != 8)) && (*(int *)(lVar8 + 4) != 0x6b)
     ) {
    local_1e0 = 0;
    lStack_1d8 = 0;
    uVar16 = 0;
    local_1d0 = 0;
    local_198 = 0;
    lStack_190 = 0;
    local_188 = 0;
    lVar10 = FUN_140252b00();
    FUN_140255c84(param_1,&local_1c8);
    uVar9 = FUN_1401b4bb8();
    FUN_1402a020c(uVar9,&local_1b8,&local_198);
    uVar9 = FUN_1400a6e70();
    fVar20 = (float)FUN_1401aa8f4(uVar9);
    local_1c8 = local_1c8 - fVar20;
    fStack_1c0 = fStack_1c0 + fVar20;
    fStack_1c4 = fStack_1c4 - fVar20;
    fStack_1bc = fStack_1bc + fVar20;
    local_1b8 = CONCAT44(fStack_1c4,local_1c8);
    _fStack_1b0 = CONCAT44(fStack_1bc,fStack_1c0);
    uVar9 = FUN_1401b4bb8();
    FUN_1402a020c(uVar9,&local_1b8,&local_1e0);
    lVar11 = FUN_1401b4b80();
    uVar1 = *(undefined4 *)(lVar11 + 0x20);
    fVar20 = *(float *)(lVar11 + 0x24);
    uVar9 = *(undefined8 *)(lVar11 + 0x20);
    if ((iVar19 != 0) && (lStack_1d8 - local_1e0 >> 3 != 0)) {
      do {
        bVar3 = false;
        uVar18 = 0;
        uVar17 = lStack_190 - local_198 >> 3;
        iVar19 = DAT_14040b7ac;
        if (uVar17 != 0) {
          do {
            if (DAT_14040b7b0 < 171.802) {
              iVar19 = iVar19 - DAT_14040b7a8;
              DAT_14040b7ac = iVar19;
            }
            if (*(longlong *)(local_1e0 + uVar16 * 8) == *(longlong *)(local_198 + uVar18 * 8)) {
              bVar3 = true;
              break;
            }
            uVar18 = (ulonglong)((int)uVar18 + 1);
          } while (uVar18 < uVar17);
        }
        FUN_14028f8e4(*(undefined8 *)(local_1e0 + uVar16 * 8),&local_1e8);
        fVar21 = (float)FUN_14009045c(0x578);
        iVar19 = (int)(longlong)(fVar21 * 20.0 + 50.0) + -0x100;
        local_180 = local_1e8;
        local_17c = local_1e4;
        uVar12 = FUN_1401b4b80();
        puVar13 = (undefined4 *)FUN_1402a6e80(uVar12,local_b8,&local_180);
        local_1e8 = *puVar13;
        local_1e4 = (float)puVar13[1];
        if (local_1a0 == 0) {
          sVar6 = FUN_140292ca0(*(undefined8 *)(local_1e0 + uVar16 * 8));
          if (((sVar6 != 0) || (*(short *)(*(longlong *)(local_1e0 + uVar16 * 8) + 6) != 0)) &&
             (cVar5 = FUN_14028ee88(*(undefined8 *)(local_1e0 + uVar16 * 8)), cVar5 != '\0')) {
            local_170 = 0;
            local_16c = 0;
            local_210 = &local_170;
            local_230 = (undefined8 *)&local_160;
            local_238 = 0;
            iVar7 = 0;
            lVar11 = lVar10;
            fVar21 = local_1e4;
            local_220 = iVar19;
            local_160 = uVar1;
            local_15c = fVar20;
LAB_140247c3d:
            local_1f0 = 0;
            local_1f8 = 0;
            local_200 = 0;
            local_208 = 0;
            local_218 = 0;
            local_228 = 0;
            FUN_1400826b4(lVar11,local_1e8,fVar21,iVar7);
          }
        }
        else if (local_1a0 == 1) {
          if (DAT_14040b7b0 < 79.587) {
            DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
          }
          cVar5 = FUN_14028ec64(*(undefined8 *)(local_1e0 + uVar16 * 8));
          if (cVar5 != '\0') {
            fVar21 = (float)FUN_14009045c(1000);
            local_220 = (int)(longlong)(fVar21 * 60.0 + 190.0) + -0x100;
            local_150 = 0;
            local_14c = 0;
            local_1f0 = 0;
            local_1f8 = 0;
            local_200 = 0;
            local_208 = 0;
            local_210 = &local_150;
            local_218 = 0;
            local_228 = 0;
            local_230 = (undefined8 *)&local_140;
            local_238 = 0;
            local_140 = uVar1;
            local_13c = fVar20;
            FUN_1400826b4(lVar10,local_1e8,local_1e4,2);
            sVar6 = FUN_140292ca0(*(undefined8 *)(local_1e0 + uVar16 * 8));
            if (sVar6 == 0x13de) {
              DAT_14040b7b0 = DAT_14040b7b0 + 3.0;
              local_b0 = local_e0;
              local_c8 = 0xf;
              local_d0 = 0;
              local_e0[0] = 0;
              FUN_140004e60(local_e0,"game/particles.rttex",0x14);
              uVar12 = FUN_1400a6e18();
              uVar12 = FUN_1400a5b5c(uVar12,&local_a8,local_e0);
              uVar14 = FUN_140008a6c();
              lVar11 = FUN_14006970c(uVar14,uVar12,0);
              if (0xf < local_90) {
                FUN_140004184(CONCAT71(uStack_a7,local_a8),local_90 + 1,1);
              }
              local_90 = 0xf;
              local_98 = 0;
              local_a8 = 0;
              if (lVar11 != 0) {
                lVar15 = FUN_1400a2050();
                uVar2 = *(uint *)(lVar15 + 0x2ec);
                DAT_14040b7b0 = DAT_14040b7b0 + 6.0;
                fVar21 = (float)FUN_1400904a4(2000);
                local_130 = 0;
                local_12c = 0;
                iVar7 = (uVar2 / 200 & 1) + 2;
                fVar21 = local_1e4 - (fVar21 * 6.0 + 24.0) * fVar20;
                local_210 = &local_130;
                local_220 = -1;
                local_230 = (undefined8 *)&local_120;
                local_238 = 0xd;
                local_120 = uVar1;
                local_11c = fVar20;
                goto LAB_140247c3d;
              }
            }
          }
        }
        else {
          uVar12 = FUN_1400a6e70();
          cVar5 = FUN_1401ab618(uVar12,lVar8);
          if (cVar5 != '\0') {
            uVar12 = FUN_1401b4bb8();
            cVar5 = FUN_1402a08d4(uVar12,*(undefined8 *)(local_1e0 + uVar16 * 8));
            if (cVar5 == '\0') goto LAB_140248041;
          }
          sVar6 = FUN_140292ca0();
          if (sVar6 == 0) {
            if (cVar4 == '\0') {
              if (bVar3) {
                uVar12 = FUN_1400a6e70();
                cVar5 = FUN_1401ab618(uVar12,lVar8);
                if (cVar5 == '\0') {
                  uVar12 = FUN_1400a6e70();
                  cVar5 = FUN_1401ab66c(uVar12,lVar8);
                  if (cVar5 == '\0') goto LAB_140248028;
                }
              }
              DAT_14040b7b0 = DAT_14040b7b0 + 9.0;
              local_110 = 0;
              local_10c = 0;
              local_1f0 = 0;
              local_1f8 = 0;
              local_200 = 0;
              local_208 = 0;
              local_210 = &local_110;
              local_218 = 0;
              local_228 = 0;
              local_230 = (undefined8 *)&local_100;
              local_238 = 0;
              local_220 = iVar19;
              local_100 = uVar1;
              local_fc = fVar20;
              FUN_1400826b4(lVar10,local_1e8,local_1e4,1);
            }
            else {
LAB_140247fbe:
              local_f0 = 0;
              local_ec = 0;
              local_1f0 = 0;
              local_1f8 = 0;
              local_200 = 0;
              local_208 = 0;
              local_210 = &local_f0;
              local_218 = 0;
              local_228 = 0;
              local_230 = &local_1b8;
              local_238 = 0;
              local_220 = iVar19;
              local_1b8 = uVar9;
              FUN_1400826b4(lVar10,local_1e8,local_1e4,3);
              if (cVar4 != '\0') goto LAB_140248041;
            }
          }
          else if (cVar4 != '\0') goto LAB_140247fbe;
LAB_140248028:
          DAT_14040b7ac = DAT_14040b7ac + 1;
          FUN_14028ec64(*(undefined8 *)(local_1e0 + uVar16 * 8));
        }
LAB_140248041:
        uVar16 = (ulonglong)((int)uVar16 + 1);
      } while (uVar16 < (ulonglong)(lStack_1d8 - local_1e0 >> 3));
    }
    uVar16 = 0;
    if (local_198 != 0) {
      uVar16 = FUN_140004184(local_198,local_188 - local_198 >> 3,8);
      local_198 = 0;
      lStack_190 = 0;
      local_188 = 0;
    }
    if (local_1e0 != 0) {
      uVar16 = FUN_140004184(local_1e0,local_1d0 - local_1e0 >> 3,8);
    }
  }
  return uVar16;
}


