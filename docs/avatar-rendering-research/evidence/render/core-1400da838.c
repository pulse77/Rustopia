
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400da838(longlong param_1,longlong param_2,float param_3,undefined8 param_4,float param_5,
                  float *param_6,char param_7)

{
  undefined1 uVar1;
  short sVar2;
  ushort uVar3;
  longlong *plVar4;
  longlong *plVar5;
  byte bVar6;
  undefined1 uVar7;
  undefined1 uVar8;
  undefined1 uVar9;
  undefined1 uVar10;
  char cVar11;
  int iVar12;
  int iVar13;
  float *pfVar14;
  longlong lVar15;
  short *psVar16;
  longlong lVar17;
  undefined8 uVar18;
  longlong lVar19;
  undefined8 uVar20;
  undefined7 uVar21;
  longlong *plVar22;
  undefined8 *puVar23;
  undefined4 uVar24;
  ulonglong uVar25;
  uint uVar26;
  undefined1 *puVar27;
  ulonglong uVar28;
  float fVar29;
  float fVar30;
  float fVar31;
  float fVar32;
  float fVar33;
  undefined4 uVar34;
  undefined4 uVar35;
  float fVar36;
  float fVar37;
  undefined1 extraout_var [12];
  float fVar38;
  undefined1 auVar39 [16];
  undefined1 auVar40 [16];
  undefined1 auVar41 [16];
  undefined1 auVar42 [16];
  undefined1 auVar43 [16];
  undefined1 auVar44 [16];
  undefined1 auVar45 [16];
  undefined1 auVar46 [16];
  undefined1 auVar47 [16];
  undefined1 auVar48 [16];
  undefined4 in_XMM3_Dc;
  undefined4 in_XMM3_Dd;
  float fVar49;
  undefined1 auStack_268 [32];
  float *local_248;
  undefined8 *local_240;
  float local_238;
  uint local_230;
  float local_228;
  float *local_220;
  char local_218;
  undefined1 local_210;
  undefined1 local_208;
  undefined1 local_207;
  undefined1 local_206;
  undefined8 local_200;
  undefined8 local_1f0;
  float local_1e0;
  float local_1dc;
  longlong local_1d0 [2];
  undefined1 local_1c0 [16];
  undefined8 local_1b0;
  undefined8 local_1a8;
  undefined1 local_1a0 [16];
  undefined8 local_190;
  undefined8 local_188;
  undefined1 local_180 [16];
  undefined8 local_170;
  undefined8 local_168;
  undefined8 local_160;
  undefined1 local_158;
  undefined7 uStack_157;
  undefined8 local_148;
  ulonglong local_140;
  undefined1 local_138;
  undefined7 uStack_137;
  undefined8 local_128;
  ulonglong local_120;
  undefined1 local_118;
  undefined7 uStack_117;
  undefined8 local_108;
  ulonglong local_100;
  ulonglong local_f8;
  
  local_160 = 0xfffffffffffffffe;
  local_f8 = DAT_1403fff60 ^ (ulonglong)auStack_268;
  *(longlong *)(param_1 + 8) = param_2;
  *(uint *)(param_1 + 0x3c) =
       (*(uint *)(param_2 + 0x1224) >> 0x16 & 1) + (*(uint *)(param_2 + 0x1224) >> 0x15 & 1) * 2;
  fVar49 = *(float *)(param_2 + 0x1330);
  fVar29 = param_6[1];
  *(float *)(param_1 + 0x48) = *(float *)(param_2 + 0x132c) * *param_6;
  *(float *)(param_1 + 0x4c) = fVar49 * fVar29;
  lVar17 = *(longlong *)(param_1 + 8);
  local_1d0[0] = param_2;
  if (*(char *)(lVar17 + 0x1690) != '\0') {
    if (((*(longlong *)(lVar17 + 0x15d0) != 0) &&
        (lVar15 = *(longlong *)(*(longlong *)(lVar17 + 0x15d0) + 0x1c70), lVar15 != 0)) &&
       (*(char *)(lVar17 + 0x17c4) != '\0')) {
      DAT_14040a8b0 = DAT_14040a8b0 + 6.0;
      pfVar14 = (float *)FUN_14028f8e4(lVar15,&local_200);
      lVar17 = *(longlong *)(param_1 + 8);
      lVar15 = FUN_14028f920(lVar15,&local_1f0);
      local_238 = 0.0;
      local_240 = (undefined8 *)CONCAT71(local_240._1_7_,*(undefined1 *)(lVar17 + 0x1265));
      local_248 = (float *)CONCAT44(local_248._4_4_,*(undefined4 *)(param_1 + 0x2c));
      FUN_1400e6794(param_1,*pfVar14 + 16.0,*(float *)(lVar15 + 4) + 24.0,
                    *(undefined4 *)(param_1 + 0x28));
    }
    goto LAB_1400dca18;
  }
  param_3 = param_3 + *(float *)(lVar17 + 0x1250);
  fVar49 = (float)param_4 + *(float *)(lVar17 + 0x1254);
  psVar16 = (short *)FUN_1400ad08c();
  lVar17 = FUN_1400a6e18();
  if (((psVar16[3] == 0x1cd8) &&
      (iVar12 = *(int *)(*(longlong *)(param_1 + 8) + 0x17dc), iVar12 != 0)) &&
     (*(int *)(lVar17 + 0x2ec) < iVar12)) {
    return;
  }
  plVar22 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x1600);
  plVar4 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x1608);
  if (plVar22 != plVar4) {
    do {
      plVar5 = (longlong *)*plVar22;
      plVar5[2] = *(longlong *)(param_1 + 8);
      plVar5[1] = param_1;
      uVar24 = *(undefined4 *)(param_1 + 0x4c);
      *(undefined4 *)(plVar5 + 0xf) = *(undefined4 *)(param_1 + 0x48);
      *(undefined4 *)((longlong)plVar5 + 0x7c) = uVar24;
      (**(code **)(*plVar5 + 0x10))(plVar5);
      lVar17 = *(longlong *)(param_1 + 8);
      fVar29 = floorf(*(float *)(lVar17 + 0x1234));
      fVar30 = floorf(*(float *)(lVar17 + 0x1230));
      auVar39._4_4_ = (int)((ulonglong)param_4 >> 0x20);
      auVar39._0_4_ = fVar49 - 24.0;
      auVar39._8_4_ = in_XMM3_Dc;
      auVar39._12_4_ = in_XMM3_Dd;
      auVar40._4_12_ = auVar39._4_12_;
      auVar40._0_4_ = (fVar49 - 24.0) * *(float *)(param_1 + 0x4c) + fVar29;
      (**(code **)(*plVar5 + 0xd8))
                (plVar5,param_3 * *(float *)(param_1 + 0x48) + fVar30,auVar40._0_8_,param_5);
      if ((*(byte *)(plVar5 + 0x11) & 0x80) != 0) goto LAB_1400dca18;
      plVar22 = plVar22 + 1;
      param_2 = local_1d0[0];
    } while (plVar22 != plVar4);
  }
  if (2 < *(int *)(param_1 + 0x3c)) {
    FUN_1400e0190(param_1,param_3);
    goto LAB_1400dca18;
  }
  if ((*(uint *)(*(longlong *)(param_1 + 8) + 0x1228) & 0x1c00000) != 0) {
    FUN_1400e133c(param_1,param_3);
    goto LAB_1400dca18;
  }
  if ((psVar16[4] == 0x10a4) || (psVar16[4] == 0x10c0)) {
    FUN_1400e0a80(param_1,param_3);
    DAT_14040a8ac = DAT_14040a8ac + 0x3d;
    goto LAB_1400dca18;
  }
  cVar11 = FUN_14027c810();
  if (((cVar11 != '\0') && ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) == 0)) &&
     ((*(char *)(param_2 + 0x125e) == '\0' &&
      ((DAT_14040a8b0 = DAT_14040a8b0 + 195426.0, psVar16[6] != 0x139c && (param_5 == 0.0)))))) {
    lVar17 = FUN_1401b4b9c();
    lVar17 = FUN_14019c89c(lVar17 + 200);
    if (lVar17 != 0) {
      sVar2 = psVar16[6];
      if (((((sVar2 == 0xaa2) || (sVar2 == 0x136a)) || (sVar2 == 0x136c)) ||
          ((sVar2 == 0x188c || (sVar2 == 0x1f5a)))) || (sVar2 == 0x1f58)) {
        *(undefined4 *)(lVar17 + 0x3c) = 1;
      }
      else {
        *(undefined4 *)(lVar17 + 0x3c) = 4;
      }
      lVar15 = *(longlong *)(param_1 + 8);
      fVar31 = floorf(*(float *)(lVar15 + 0x1230));
      fVar29 = *(float *)(param_1 + 0x48);
      fVar32 = floorf(*(float *)(lVar15 + 0x1234));
      fVar30 = *(float *)(param_1 + 0x4c);
      cVar11 = '\a';
      uVar24 = 7;
      sVar2 = psVar16[6];
      if (sVar2 == 0xc2a) {
        cVar11 = '\t';
        uVar24 = 8;
        DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
      }
      else if (sVar2 == 0x136a) {
        cVar11 = '\x04';
        uVar24 = 0xc;
      }
      else if (sVar2 == 0x136c) {
        uVar24 = 0xc;
LAB_1400daedb:
        cVar11 = '\x06';
      }
      else if (sVar2 == 0x188c) {
        local_200 = local_1c0;
        local_1a8 = 0xf;
        local_1b0 = 0;
        local_1c0[0] = 0;
        FUN_140004e60(local_1c0,"game/particles2.rttex",0x15);
        uVar20 = FUN_1400a6e18();
        uVar20 = FUN_1400a5b5c(uVar20,&local_158,local_1c0);
        uVar18 = FUN_140008a6c();
        lVar17 = FUN_14006970c(uVar18,uVar20,0);
        if (0xf < local_140) {
          FUN_140004184(CONCAT71(uStack_157,local_158),local_140 + 1,1);
        }
        local_140 = 0xf;
        local_148 = 0;
        local_158 = 0;
        FUN_140080d10(lVar17,0);
        FUN_1400824b0(lVar17,0x10,0x10);
        cVar11 = '\x02';
        uVar24 = 1;
      }
      else if (sVar2 == 0x1f5a) {
        local_200 = local_1a0;
        local_188 = 0xf;
        local_190 = 0;
        local_1a0[0] = 0;
        FUN_140004e60(local_1a0,"game/particles2.rttex",0x15);
        uVar20 = FUN_1400a6e18();
        uVar20 = FUN_1400a5b5c(uVar20,&local_138,local_1a0);
        uVar18 = FUN_140008a6c();
        lVar17 = FUN_14006970c(uVar18,uVar20,0);
        if (0xf < local_120) {
          FUN_140004184(CONCAT71(uStack_137,local_138),local_120 + 1,1);
        }
        local_120 = 0xf;
        local_128 = 0;
        local_138 = 0;
        FUN_140080d10(lVar17,0);
        FUN_1400824b0(lVar17,0x10,0x10);
        cVar11 = '\x04';
        uVar24 = 0xe;
      }
      else if (sVar2 == 0x1f58) {
        local_200 = local_180;
        local_168 = 0xf;
        local_170 = 0;
        local_180[0] = 0;
        FUN_140004e60(local_180,"game/particles2.rttex",0x15);
        uVar20 = FUN_1400a6e18();
        uVar20 = FUN_1400a5b5c(uVar20,&local_118,local_180);
        uVar18 = FUN_140008a6c();
        lVar17 = FUN_14006970c(uVar18,uVar20,0);
        if (0xf < local_100) {
          FUN_140004184(CONCAT71(uStack_117,local_118),local_100 + 1,1);
        }
        local_100 = 0xf;
        local_108 = 0;
        local_118 = 0;
        FUN_140080d10(lVar17,0);
        FUN_1400824b0(lVar17,0x10,0x10);
        uVar24 = 0xe;
        goto LAB_1400daedb;
      }
      fVar33 = (float)FUN_14009045c(100);
      uVar34 = FUN_14008c478();
      uVar35 = FUN_14008c478();
      local_200 = (undefined1 *)0x0;
      local_1f0 = CONCAT44(uVar34,uVar35);
      local_1e0 = param_3 * fVar29 + fVar31;
      local_1dc = (fVar49 - 24.0) * fVar30 + fVar32;
      uVar20 = FUN_1401b4b80();
      local_210 = 0;
      local_218 = '\0';
      local_220 = (float *)&local_200;
      local_228 = 0.0;
      local_230 = 0xffffff80;
      local_238 = 1.4013e-45;
      local_240 = &local_1f0;
      local_248 = &local_1e0;
      FUN_1402a70d8(uVar20,lVar17,cVar11 + (0.0 < fVar33),uVar24);
      *(undefined4 *)(lVar17 + 0x3c) = 2;
    }
  }
  if ((psVar16[1] == 0x6f4) && ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) == 0)) {
    FUN_1400df694(param_1,param_3);
    DAT_14040a8ac = DAT_14040a8ac + 99;
    goto LAB_1400dca18;
  }
  if ((*(char *)(*(longlong *)(param_1 + 8) + 0x1294) == '\x06') &&
     ((((sVar2 = psVar16[6], sVar2 == 0x48e || (sVar2 == 0x68a)) || (sVar2 == 0x7b2)) ||
      ((sVar2 == 0xa52 || (*psVar16 == 0x12d4)))))) {
    lVar17 = FUN_1401b4b9c();
    iVar12 = FUN_14029b208(*(undefined8 *)(lVar17 + 8));
    if (iVar12 != 9) {
      return;
    }
    if (*psVar16 == 0x12d4) {
      return;
    }
  }
  lVar17 = *(longlong *)(param_1 + 8);
  if ((*(char *)(lVar17 + 0x1294) == '\t') &&
     (((iVar12 = *(int *)(lVar17 + 0x1258), iVar12 == 0x118 || (iVar12 == 0x4e8)) ||
      ((iVar12 == 0x1810 || (iVar12 == 0x191a)))))) {
    local_248 = (float *)CONCAT44(local_248._4_4_,iVar12);
    FUN_1400dd354(param_1,param_3);
    goto LAB_1400dca18;
  }
  if (*(char *)(lVar17 + 0x130d) != '\0') {
    local_248 = (float *)CONCAT44(local_248._4_4_,*(undefined4 *)(lVar17 + 0x1258));
    FUN_1400de030(param_1,param_3);
    goto LAB_1400dca18;
  }
  uVar28 = (ulonglong)(uint)param_5;
  FUN_1400da540(param_1,uVar28);
  lVar17 = *(longlong *)(param_1 + 8);
  uVar1 = *(undefined1 *)(lVar17 + 0x1265);
  local_206 = uVar1;
  fVar29 = floorf(*(float *)(lVar17 + 0x1230));
  fVar29 = fVar29 + param_3 * *(float *)(param_1 + 0x48);
  fVar30 = floorf(*(float *)(lVar17 + 0x1234));
  uVar24 = extraout_var._0_4_;
  uVar34 = extraout_var._4_4_;
  uVar35 = extraout_var._8_4_;
  fVar30 = fVar30 + fVar49 * *(float *)(param_1 + 0x4c);
  if ((((psVar16[3] + 0xdfa0U & 0xfff9) == 0) && ((*(byte *)(lVar17 + 0x1226) & 1) == 0)) &&
     (psVar16[1] != 0x13e0)) {
    fVar30 = fVar30 - *(float *)(param_1 + 0x4c) * 5.0;
  }
  fVar31 = *(float *)(lVar17 + 0x12b4);
  if (*(float *)(lVar17 + 0x12bc) <= *(float *)(lVar17 + 0x12b4)) {
    fVar31 = *(float *)(lVar17 + 0x12bc);
  }
  fVar32 = 0.0;
  if (fVar31 <= 0.0) {
    fVar32 = fVar31;
  }
  fVar32 = fVar32 * *(float *)(param_1 + 0x4c);
  DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
  fVar31 = 3.0;
  if (((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) == 0) &&
     (bVar6 = FUN_1400b8f08(), (bVar6 & 1) == 0)) {
    cVar11 = FUN_14027bdac(psVar16[3]);
    if (cVar11 == '\0') {
      sVar2 = psVar16[3];
      if (sVar2 == 0x18e8) {
        fVar32 = *(float *)(param_1 + 0x4c) * 3.0;
      }
      else if (sVar2 == 0x1f0e) {
        fVar32 = fVar32 + *(float *)(param_1 + 0x4c) * 3.0;
        DAT_14040a8ac = DAT_14040a8ac + 1;
      }
      else {
        if (((sVar2 == 0x1c80) || (sVar2 == 0x1c82)) || (sVar2 == 0x1eee)) {
          fVar32 = fVar32 + *(float *)(param_1 + 0x4c) * 4.0;
          fVar30 = fVar30 - fVar32;
          goto LAB_1400db3f7;
        }
        if (sVar2 == 0x1f52) {
          fVar32 = fVar32 - *(float *)(param_1 + 0x4c);
        }
        else {
          if (sVar2 != 0x1cd8) {
            if (sVar2 == 0x2f8) {
              fVar32 = fVar32 + -2.0;
              DAT_14040a8b0 = DAT_14040a8b0 + 117343.0;
              fVar30 = fVar30 + fVar32;
              DAT_14040a8ac = DAT_14040a8ac + 0x16;
            }
            else if ((((sVar2 == 0x2fe) || (sVar2 == 0x4fa)) || (sVar2 == 0x62e)) ||
                    (((sVar2 == 0x950 || (sVar2 == 0x95a)) || (sVar2 == 0x10a6)))) {
              fVar30 = fVar30 + *(float *)(param_1 + 0x4c);
              fVar32 = fVar32 + -1.0;
            }
            else if (((sVar2 + 0xdfa0U & 0xfff9) == 0) &&
                    ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) == 0)) {
              fVar32 = fVar32 + 8.0;
            }
            goto LAB_1400db3f7;
          }
          fVar32 = fVar32 + *(float *)(param_1 + 0x4c) * 6.0;
        }
      }
      fVar30 = fVar30 - fVar32;
    }
    else {
      if (((psVar16[3] == 0x18c2) || (psVar16[3] == 0x1bea)) || (psVar16[3] == 0x1f28)) {
        fVar32 = fVar32 - *(float *)(param_1 + 0x4c) * 3.0;
      }
      else {
        fVar32 = fVar32 + -0.5;
      }
      fVar30 = fVar30 + fVar32;
      iVar12 = FUN_1402d3d58();
      uVar28 = (ulonglong)(uint)(iVar12 / 100);
      if (iVar12 % 100 == 0x61) {
        DAT_14040a8b0 = DAT_14040a8b0 + (float)(int)DAT_14040a8a8;
      }
    }
  }
LAB_1400db3f7:
  bVar6 = FUN_1400b8f08(*(undefined8 *)(param_1 + 8));
  if (((bVar6 & 1) == 0) && (psVar16[3] == 0x1b46)) {
    if ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) == 0) {
      fVar33 = 4.0;
    }
    else {
      fVar33 = 0.0;
    }
    fVar30 = fVar30 - fVar33 * *(float *)(param_1 + 0x4c);
  }
  local_240._0_1_ = uVar1;
  local_248._0_4_ = (float)*(undefined4 *)(param_1 + 0x2c);
  FUN_1400e28a4(param_1,fVar29);
  uVar3 = psVar16[8];
  lVar17 = FUN_1400a20d8();
  local_1f0 = (ulonglong)uVar3 * 0x378 + *(longlong *)(lVar17 + 8);
  DAT_14040a8b0 = DAT_14040a8b0 + 127066.0;
  local_230._0_1_ = 1;
  local_238 = (float)((uint)local_238 & 0xffffff00);
  local_248 = (float *)CONCAT44(local_248._4_4_,*(undefined4 *)(param_1 + 0x2c));
  local_240._0_1_ = uVar1;
  FUN_1400ea728(param_1,fVar29);
  uVar3 = psVar16[1];
  lVar17 = FUN_1400a20d8();
  puVar27 = (undefined1 *)((ulonglong)uVar3 * 0x378 + *(longlong *)(lVar17 + 8));
  if ((puVar27 == (undefined1 *)0x0) || (local_207 = 1, *(int *)(puVar27 + 0x58) != 8)) {
    local_207 = 0;
  }
  lVar17 = *(longlong *)(param_1 + 8);
  uVar1 = *(undefined1 *)(lVar17 + 0x1226);
  cVar11 = *(char *)(lVar17 + 0x1294);
  uVar21 = (undefined7)(uVar28 >> 8);
  iVar12 = *(int *)(lVar17 + 0x1284);
  local_208 = puVar27 != (undefined1 *)0x0;
  local_200 = puVar27;
  uVar7 = FUN_1400d5f4c();
  uVar28 = CONCAT71((int7)((ulonglong)puVar27 >> 8),uVar7);
  local_220 = (float *)CONCAT71(local_220._1_7_,cVar11 == '\x05');
  local_228 = (float)CONCAT31(local_228._1_3_,iVar12 == 0x18);
  local_230 = CONCAT31(local_230._1_3_,iVar12 == 0);
  local_238 = (float)CONCAT31(local_238._1_3_,cVar11 == '\x04');
  local_240 = (undefined8 *)(CONCAT71(local_240._1_7_,uVar1) & 0xffffffffffffff01);
  local_248 = (float *)CONCAT71(local_248._1_7_,local_207);
  cVar11 = FUN_1400efd84(param_1,CONCAT71(uVar21,*(char *)(*(longlong *)(param_1 + 8) + 0x1294) ==
                                                 '\x18'),uVar28,local_208);
  uVar1 = local_206;
  if (cVar11 != '\0') {
    local_230 = CONCAT31(local_230._1_3_,local_206);
    local_238 = *(float *)(*(longlong *)(param_1 + 8) + 0x12c4);
    local_240 = (undefined8 *)CONCAT44(local_240._4_4_,(uint)(ushort)psVar16[5]);
    local_248 = (float *)CONCAT44(local_248._4_4_,*(undefined4 *)(param_1 + 0x2c));
    FUN_1400e4a9c(param_1,fVar29);
  }
  local_248 = (float *)CONCAT71(local_248._1_7_,uVar1);
  FUN_1400e60c8(param_1,fVar29);
  uVar3 = psVar16[4];
  lVar17 = FUN_1400a20d8();
  if (*(int *)((ulonglong)uVar3 * 0x378 + 0x58 + *(longlong *)(lVar17 + 8)) == 0xd) {
    local_240 = (undefined8 *)CONCAT71(local_240._1_7_,uVar1);
    local_248 = (float *)CONCAT44(local_248._4_4_,*(undefined4 *)(param_1 + 0x2c));
    FUN_1400eaff4(param_1,fVar29);
  }
  if ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) == 0) {
    local_238 = param_5;
    local_240 = (undefined8 *)CONCAT71(local_240._1_7_,uVar1);
    local_248 = (float *)CONCAT44(local_248._4_4_,*(undefined4 *)(param_1 + 0x2c));
    FUN_1400e6794(param_1,fVar29);
  }
  else if (*(int *)(param_1 + 0x34) == 0) {
    local_238 = 0.0;
    local_240 = (undefined8 *)CONCAT71(local_240._1_7_,uVar1);
    local_248 = (float *)CONCAT44(local_248._4_4_,*(undefined4 *)(param_1 + 0x2c));
    FUN_1400e6794(param_1,fVar29);
  }
  cVar11 = FUN_14027bb60(psVar16[3]);
  if ((((((cVar11 == '\0') || (cVar11 = FUN_14027bfd0(psVar16[3]), cVar11 != '\0')) ||
        (sVar2 = psVar16[3], sVar2 == 0xc02)) || ((sVar2 == 0x1048 || (sVar2 == 0x139e)))) ||
      (sVar2 == 0x145c)) ||
     (((sVar2 == 0x1214 || (sVar2 == 0x1b54)) ||
      (cVar11 = FUN_14027c020(psVar16[5]), cVar11 != '\0')))) {
    cVar11 = FUN_14027d6dc(psVar16[3]);
    if (cVar11 == '\0') {
      local_228 = (float)((uint)local_228 & 0xffffff00);
      local_230 = CONCAT31(local_230._1_3_,uVar1);
      local_238 = *(float *)(param_1 + 0x2c);
      local_240 = (undefined8 *)CONCAT44(local_240._4_4_,*(undefined4 *)(param_1 + 0x28));
      local_248 = (float *)CONCAT44(local_248._4_4_,fVar32);
      FUN_1400e6dc8(param_1,fVar29);
      if (DAT_14040a8b0 < 131.306) {
        DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
      }
    }
    if ((psVar16[3] != 0xc9e) && (psVar16[3] != 0x1eee)) {
      local_230 = 0xffffffff;
      local_238 = (float)CONCAT31(local_238._1_3_,uVar1);
      local_240 = (undefined8 *)CONCAT44(local_240._4_4_,param_5);
      local_248 = (float *)CONCAT44(local_248._4_4_,*(undefined4 *)(param_1 + 0x2c));
      FUN_1400e9828(param_1,fVar29);
    }
    cVar11 = FUN_14027d6dc(psVar16[3]);
    if (cVar11 != '\0') {
      DAT_14040a8b0 = DAT_14040a8b0 + 218609.0;
      local_228 = (float)((uint)local_228 & 0xffffff00);
      local_230 = CONCAT31(local_230._1_3_,uVar1);
      local_238 = *(float *)(param_1 + 0x2c);
      local_240 = (undefined8 *)CONCAT44(local_240._4_4_,*(undefined4 *)(param_1 + 0x28));
      local_248 = (float *)CONCAT44(local_248._4_4_,fVar32);
      FUN_1400e6dc8(param_1,fVar29);
    }
    cVar11 = FUN_14027c020(psVar16[5]);
    if (cVar11 != '\0') {
      local_228 = (float)((uint)local_228 & 0xffffff00);
      local_230 = CONCAT31(local_230._1_3_,uVar1);
      local_238 = *(float *)(param_1 + 0x2c);
      local_240 = (undefined8 *)CONCAT44(local_240._4_4_,*(undefined4 *)(param_1 + 0x28));
      local_248 = (float *)CONCAT44(local_248._4_4_,fVar32);
      FUN_1400e6dc8(param_1,fVar29);
    }
  }
  local_238 = (float)CONCAT31(local_238._1_3_,uVar1);
  local_240 = (undefined8 *)CONCAT44(local_240._4_4_,*(undefined4 *)(param_1 + 0x2c));
  local_248._0_4_ = (float)*(undefined4 *)(param_1 + 0x28);
  FUN_1400ea14c(param_1,fVar29);
  local_240 = (undefined8 *)CONCAT71(local_240._1_7_,uVar1);
  local_248._0_4_ = *(float *)(param_1 + 0x2c);
  FUN_1400e46a4(param_1,fVar29);
  cVar11 = FUN_14027bdac(psVar16[3]);
  if ((cVar11 == '\0') || (psVar16[3] == 0x3f4)) {
    if ((psVar16[3] == 0x3f4) ||
       (((psVar16[3] == 0x1de6 || (cVar11 = FUN_14027c760(psVar16[3]), cVar11 != '\0')) ||
        (cVar11 = FUN_14027bed4(psVar16[3]), cVar11 != '\0')))) {
      iVar12 = 0;
      uVar26 = (uint)DAT_14040a8b0;
      uVar28 = (ulonglong)uVar26;
      DAT_14040a8ac = DAT_14040a8ac - (uVar26 + (int)DAT_14040a8a8);
      if (psVar16[3] == 0xecc) {
        DAT_14040a8ac = DAT_14040a8ac - (uVar26 + (int)DAT_14040a8a8);
        iVar13 = FUN_1402d3d58();
        uVar28 = (ulonglong)(uint)(iVar13 % 100);
        iVar12 = 1;
        local_230 = 3;
        if (iVar13 % 100 == 0x3c) {
          DAT_14040a8b0 = DAT_14040a8b0 + (float)(int)DAT_14040a8a8;
          iVar12 = 1;
        }
      }
      else {
        local_230 = 2;
        if (psVar16[3] == 0x1de6) {
          local_230 = 0xffffffff;
        }
      }
      local_238 = (float)CONCAT31(local_238._1_3_,uVar1);
      local_240 = (undefined8 *)CONCAT44(local_240._4_4_,param_5);
      local_248._0_4_ = *(float *)(param_1 + 0x2c);
      FUN_1400e9828(param_1,fVar29,(float)iVar12 + fVar30,psVar16[2]);
      cVar11 = FUN_14027d6dc(psVar16[3]);
      if (cVar11 == '\0') {
        local_228 = (float)((uint)local_228 & 0xffffff00);
        local_230 = CONCAT31(local_230._1_3_,uVar1);
        local_238 = *(float *)(param_1 + 0x2c);
        local_240 = (undefined8 *)CONCAT44(local_240._4_4_,*(undefined4 *)(param_1 + 0x28));
        local_248._0_4_ = fVar32;
        FUN_1400e6dc8(param_1,fVar29);
      }
      if ((psVar16[3] != 0xecc) && (psVar16[3] != 0x1de6)) {
        auVar47._4_4_ = uVar24;
        auVar47._0_4_ = fVar30;
        auVar47._8_4_ = uVar34;
        auVar47._12_4_ = uVar35;
        auVar48._4_12_ = auVar47._4_12_;
        auVar48._0_4_ = fVar30 + 1.0;
        local_230 = 1;
        local_238 = (float)CONCAT31(local_238._1_3_,uVar1);
        local_240 = (undefined8 *)CONCAT44(local_240._4_4_,param_5);
        local_248._0_4_ = *(float *)(param_1 + 0x2c);
        FUN_1400e9828(param_1,fVar29,auVar48._0_8_,psVar16[2]);
      }
      cVar11 = FUN_14027d6dc(psVar16[3]);
      if (cVar11 == '\0') goto LAB_1400dbeee;
      DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
      goto LAB_1400dbeb8;
    }
    cVar11 = FUN_14027c788(psVar16[3]);
    if (cVar11 != '\0') {
      pfVar14 = (float *)(*(longlong *)(param_1 + 8) + 0x12b4);
      local_230 = (*pfVar14 <= -0.5 && *pfVar14 != -0.5) + 2;
      auVar41._4_4_ = uVar24;
      auVar41._0_4_ = fVar30;
      auVar41._8_4_ = uVar34;
      auVar41._12_4_ = uVar35;
      auVar42._4_12_ = auVar41._4_12_;
      auVar42._0_4_ = fVar30 + 1.0;
      local_238 = (float)CONCAT31(local_238._1_3_,uVar1);
      local_240 = (undefined8 *)CONCAT44(local_240._4_4_,param_5);
      local_248._0_4_ = *(float *)(param_1 + 0x2c);
      FUN_1400e9828(param_1,fVar29,auVar42._0_8_,psVar16[2]);
      cVar11 = FUN_14027d6dc(psVar16[3]);
      if (cVar11 == '\0') {
        local_228 = (float)((uint)local_228 & 0xffffff00);
        local_230 = CONCAT31(local_230._1_3_,uVar1);
        local_238 = *(float *)(param_1 + 0x2c);
        local_240 = (undefined8 *)CONCAT44(local_240._4_4_,*(undefined4 *)(param_1 + 0x28));
        local_248._0_4_ = fVar32;
        FUN_1400e6dc8(param_1,fVar29);
      }
      goto LAB_1400db91b;
    }
    cVar11 = FUN_14027bd20(psVar16[3]);
    if (((cVar11 != '\0') || (psVar16[3] == 0x2f8)) ||
       ((psVar16[3] == 0xc02 || (psVar16[3] == 0x1ee4)))) {
      DAT_14040a8b0 = DAT_14040a8b0 + 15926.5;
      lVar17 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
      if (((((((*(short *)(lVar17 + 4) != 0xd88) ||
              (lVar17 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)), *(short *)(lVar17 + 6) == 0xc9e
              )) || (lVar17 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)),
                    *(short *)(lVar17 + 6) == 0x1b54)) ||
            ((lVar17 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)), *(short *)(lVar17 + 6) == 0x1360
             || (lVar17 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)),
                *(short *)(lVar17 + 6) == 0x1458)))) ||
           (lVar17 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)), *(short *)(lVar17 + 6) == 0x1f3a))
          || ((((lVar17 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)),
                *(short *)(lVar17 + 6) == 0x1eee ||
                (lVar17 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)),
                *(short *)(lVar17 + 6) == 0x15c8)) ||
               ((lVar17 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)),
                *(short *)(lVar17 + 6) == 0x15a8 ||
                ((((lVar17 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)),
                   *(short *)(lVar17 + 6) == 0x15b2 ||
                   (lVar17 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)),
                   *(short *)(lVar17 + 6) == 0x15b6)) ||
                  (lVar17 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)),
                  *(short *)(lVar17 + 6) == 0x15ba)) ||
                 ((lVar17 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)),
                  *(short *)(lVar17 + 6) == 0x15ce ||
                  (lVar17 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)),
                  *(short *)(lVar17 + 6) == 0x15be)))))))) ||
              (lVar17 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)),
              *(short *)(lVar17 + 6) == 0x1bce)))) ||
         (((lVar17 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)), *(short *)(lVar17 + 6) == 0x1d5e
           || (lVar17 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)),
              *(short *)(lVar17 + 6) == 0x1d6a)) ||
          ((lVar17 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)), *(short *)(lVar17 + 6) == 0x1e4c
           || ((lVar17 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)),
               *(short *)(lVar17 + 6) == 0x1e52 ||
               ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) != 0)))))))) {
        cVar11 = FUN_14027c798(psVar16[3]);
        if (cVar11 != '\0') {
          auVar45._4_4_ = uVar24;
          auVar45._0_4_ = fVar30;
          auVar45._8_4_ = uVar34;
          auVar45._12_4_ = uVar35;
          auVar46._4_12_ = auVar45._4_12_;
          auVar46._0_4_ = fVar30 - 1.0;
          local_230 = 2;
          local_238 = (float)CONCAT31(local_238._1_3_,uVar1);
          local_240 = (undefined8 *)CONCAT44(local_240._4_4_,param_5);
          local_248._0_4_ = *(float *)(param_1 + 0x2c);
          FUN_1400e9828(param_1,fVar29,auVar46._0_8_,psVar16[2]);
        }
        cVar11 = FUN_14027d6dc(psVar16[3]);
        if (cVar11 == '\0') {
          local_228 = (float)((uint)local_228 & 0xffffff00);
          local_230 = CONCAT31(local_230._1_3_,uVar1);
          local_238 = *(float *)(param_1 + 0x2c);
          local_240 = (undefined8 *)CONCAT44(local_240._4_4_,*(undefined4 *)(param_1 + 0x28));
          local_248._0_4_ = fVar32;
          FUN_1400e6dc8(param_1,fVar29);
        }
        cVar11 = FUN_14027c798(psVar16[3]);
        if (cVar11 != '\0') {
          local_230 = 1;
          goto LAB_1400db8f7;
        }
        goto LAB_1400db91b;
      }
      auVar43._4_4_ = uVar24;
      auVar43._0_4_ = fVar30;
      auVar43._8_4_ = uVar34;
      auVar43._12_4_ = uVar35;
      auVar44._4_12_ = auVar43._4_12_;
      auVar44._0_4_ = fVar30 - 1.0;
      local_230 = 0;
      local_238 = (float)CONCAT31(local_238._1_3_,uVar1);
      local_240 = (undefined8 *)CONCAT44(local_240._4_4_,param_5);
      local_248._0_4_ = *(float *)(param_1 + 0x2c);
      FUN_1400e9828(param_1,fVar29,auVar44._0_8_,psVar16[2]);
    }
  }
  else {
    cVar11 = FUN_14027d6dc(psVar16[3]);
    if (cVar11 == '\0') {
      local_228 = (float)((uint)local_228 & 0xffffff00);
      local_230 = CONCAT31(local_230._1_3_,uVar1);
      local_238 = *(float *)(param_1 + 0x2c);
      local_240 = (undefined8 *)CONCAT44(local_240._4_4_,*(undefined4 *)(param_1 + 0x28));
      local_248._0_4_ = fVar32;
      FUN_1400e6dc8(param_1,fVar29);
    }
    local_230 = 0;
LAB_1400db8f7:
    local_238 = (float)CONCAT31(local_238._1_3_,uVar1);
    local_240 = (undefined8 *)CONCAT44(local_240._4_4_,param_5);
    local_248._0_4_ = *(float *)(param_1 + 0x2c);
    FUN_1400e9828(param_1,fVar29);
LAB_1400db91b:
    cVar11 = FUN_14027d6dc(psVar16[3]);
    if (cVar11 != '\0') {
LAB_1400dbeb8:
      local_228 = (float)((uint)local_228 & 0xffffff00);
      local_230 = CONCAT31(local_230._1_3_,uVar1);
      local_238 = *(float *)(param_1 + 0x2c);
      local_240 = (undefined8 *)CONCAT44(local_240._4_4_,*(undefined4 *)(param_1 + 0x28));
      local_248._0_4_ = fVar32;
      FUN_1400e6dc8(param_1,fVar29);
    }
  }
LAB_1400dbeee:
  if ((local_1f0 == 0) || (((byte)((ushort)*(undefined2 *)(local_1f0 + 0x72) >> 0xd) & 1) == 0)) {
    local_230 = local_230 & 0xffffff00;
    local_238 = (float)((uint)local_238 & 0xffffff00);
    local_240 = (undefined8 *)CONCAT71(local_240._1_7_,uVar1);
    local_248._0_4_ = *(float *)(param_1 + 0x2c);
    FUN_1400ea728(param_1,fVar29);
  }
  uVar3 = psVar16[7];
  lVar17 = FUN_1400a20d8();
  iVar12 = *(int *)((ulonglong)uVar3 * 0x378 + 0x58 + *(longlong *)(lVar17 + 8));
  sVar2 = psVar16[7];
  uVar20 = FUN_1400a20d8();
  lVar17 = FUN_140278860(uVar20,sVar2);
  uVar26 = 0;
  if (((byte)((ushort)*(undefined2 *)(lVar17 + 0x72) >> 0xd) & 1) == 0) {
    uVar26 = (uint)(iVar12 - 0xfU < 3);
  }
  sVar2 = psVar16[4];
  uVar20 = FUN_1400a20d8();
  lVar17 = FUN_140278860(uVar20,sVar2);
  if (((byte)((ushort)*(undefined2 *)(lVar17 + 0x72) >> 0xd) & 1) != 0) {
    uVar26 = 2;
  }
  uVar3 = psVar16[4];
  lVar17 = FUN_1400a20d8();
  if (*(int *)((ulonglong)uVar3 * 0x378 + 0x58 + *(longlong *)(lVar17 + 8)) == 0xd) {
    uVar26 = 0xffffffff;
    DAT_14040a8ac = DAT_14040a8ac + 1;
  }
  if (uVar26 == 0) {
    DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
    local_240 = (undefined8 *)CONCAT71(local_240._1_7_,uVar1);
    local_248._0_4_ = *(float *)(param_1 + 0x2c);
    FUN_1400eaff4(param_1,fVar29);
  }
  local_240._0_1_ = uVar1;
  local_248._0_4_ = *(float *)(param_1 + 0x2c);
  FUN_1400eb55c(param_1,fVar29);
  if (uVar26 == 1) {
    DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
    local_240._0_1_ = uVar1;
    local_248._0_4_ = *(float *)(param_1 + 0x2c);
    FUN_1400eaff4(param_1,fVar29);
  }
  local_240 = (undefined8 *)CONCAT71(local_240._1_7_,uVar1);
  local_248 = (float *)CONCAT44(local_248._4_4_,*(undefined4 *)(param_1 + 0x2c));
  FUN_1400ebc04(param_1,fVar29);
  DAT_14040a8b0 = DAT_14040a8b0 + 2.0;
  if (uVar26 == 2) {
    local_240 = (undefined8 *)CONCAT71(local_240._1_7_,uVar1);
    local_248 = (float *)CONCAT44(local_248._4_4_,*(undefined4 *)(param_1 + 0x2c));
    FUN_1400eaff4(param_1,fVar29);
  }
  if ((local_1f0 != 0) && (((byte)((ushort)*(undefined2 *)(local_1f0 + 0x72) >> 0xd) & 1) != 0)) {
    local_230 = local_230 & 0xffffff00;
    local_238 = (float)((uint)local_238 & 0xffffff00);
    local_240 = (undefined8 *)CONCAT71(local_240._1_7_,uVar1);
    local_248 = (float *)CONCAT44(local_248._4_4_,*(undefined4 *)(param_1 + 0x2c));
    FUN_1400ea728(param_1,fVar29);
  }
  local_248._0_1_ = uVar1;
  uVar25 = (ulonglong)*(uint *)(param_1 + 0x2c);
  FUN_1400ec338(param_1,fVar29);
  puVar27 = local_200;
  if ((local_200 == (undefined1 *)0x0) || (*(int *)(local_200 + 0x58) != 8)) {
    uVar28 = uVar28 & 0xffffffffffffff00;
  }
  else {
    uVar28 = 1;
  }
  local_248 = (float *)((ulonglong)local_248._1_7_ << 8);
  cVar11 = FUN_1400efd04(param_1,local_208,uVar28,
                         CONCAT71((int7)(uVar25 >> 8),
                                  *(undefined1 *)(*(longlong *)(param_1 + 8) + 0x1226)) &
                         0xffffffffffffff01);
  if (cVar11 != '\0') {
    local_228 = param_5;
    local_230 = CONCAT31(local_230._1_3_,uVar1);
    local_238 = *(float *)(param_1 + 0x2c);
    local_240 = (undefined8 *)CONCAT44(local_240._4_4_,*(undefined4 *)(param_1 + 0x28));
    local_248 = (float *)CONCAT44(local_248._4_4_,(uint)(ushort)psVar16[5]);
    FUN_1400ec798(param_1,fVar29);
  }
  uVar7 = *(undefined1 *)(*(longlong *)(param_1 + 8) + 0x1226);
  uVar8 = FUN_1400d5f0c(*(longlong *)(param_1 + 8),1);
  uVar9 = FUN_1400d5f74(puVar27);
  uVar10 = FUN_1400d5f4c(*(undefined8 *)(param_1 + 8));
  local_238 = (float)(CONCAT31(local_238._1_3_,uVar7) & 0xffffff01);
  local_240 = (undefined8 *)CONCAT71(local_240._1_7_,uVar8);
  local_248 = (float *)CONCAT71(local_248._1_7_,uVar9);
  cVar11 = FUN_1400efe28(param_1,*(char *)(*(longlong *)(param_1 + 8) + 0x1294) == '\x18',uVar10,
                         local_208);
  if (cVar11 != '\0') {
    local_230 = CONCAT31(local_230._1_3_,uVar1);
    local_238 = *(float *)(*(longlong *)(param_1 + 8) + 0x12c4);
    local_240 = (undefined8 *)CONCAT44(local_240._4_4_,(uint)(ushort)psVar16[5]);
    local_248 = (float *)CONCAT44(local_248._4_4_,*(undefined4 *)(param_1 + 0x2c));
    FUN_1400e4a9c(param_1,fVar29);
  }
  if (((psVar16[3] == 0x3f4) || (cVar11 = FUN_14027c760(psVar16[3]), cVar11 != '\0')) ||
     (cVar11 = FUN_14027bed4(psVar16[3]), cVar11 != '\0')) {
    if (DAT_14040a8b0 < 5.57918) {
      DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
    }
    local_228 = (float)((uint)local_228 & 0xffffff00);
    local_230 = CONCAT31(local_230._1_3_,uVar1);
    local_238 = *(float *)(param_1 + 0x2c);
    local_240 = (undefined8 *)CONCAT44(local_240._4_4_,*(undefined4 *)(param_1 + 0x28));
    local_248 = (float *)CONCAT44(local_248._4_4_,fVar32);
    FUN_1400e9190(param_1,fVar29);
  }
  if (((param_5 == 0.0) &&
      (((sVar2 = psVar16[6], sVar2 == 0xc3e || (sVar2 == 0x1774)) ||
       ((sVar2 == 0x1c88 || (sVar2 == 0x1ee6)))))) &&
     ((uVar20 = 1, (*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) == 0 &&
      (*(char *)(local_1d0[0] + 0x125e) == '\0')))) {
    uVar18 = FUN_1400a6ea0();
    lVar17 = FUN_1402a5bcc(uVar18,sVar2,0);
    if (lVar17 != 0) {
      *(undefined4 *)(lVar17 + 0x3c) = 1;
      iVar12 = DAT_14040a8ac;
      uVar24 = 7;
      DAT_14040a8ac = DAT_14040a8ac + 0x4d;
      lVar15 = *(longlong *)(param_1 + 8);
      fVar32 = floorf(*(float *)(lVar15 + 0x1230));
      fVar30 = *(float *)(param_1 + 0x48);
      fVar33 = floorf(*(float *)(lVar15 + 0x1234));
      fVar33 = fVar33 + (fVar49 - 34.0) * *(float *)(param_1 + 0x4c);
      DAT_14040a8ac = iVar12 + 0x6d;
      if (psVar16[6] == 0x1774) {
        if (DAT_14040a8b0 < 157.123) {
          DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
        }
        uVar24 = 0;
        uVar20 = 6;
        fVar33 = floorf(*(float *)(*(longlong *)(param_1 + 8) + 0x1234));
        fVar33 = fVar33 + (fVar49 - 31.0) * *(float *)(param_1 + 0x4c);
      }
      else if (psVar16[6] == 0x1c88) {
        uVar24 = 4;
        DAT_14040a8b0 = DAT_14040a8b0 + -456.395;
        uVar20 = 2;
      }
      else if (psVar16[6] == 0x1ee6) {
        uVar24 = 0x19;
        uVar20 = 3;
      }
      fVar36 = (float)FUN_14009045c(3000);
      fVar37 = (float)FUN_14009045c(0x9c4);
      fVar49 = ABS(*(float *)(local_1d0[0] + 0x123c) / 2000.0);
      DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
      fVar38 = 0.5;
      if (fVar49 <= 0.5) {
        fVar38 = fVar49;
      }
      local_1e0 = 0.0;
      local_1dc = 0.0;
      local_200 = (undefined1 *)
                  CONCAT44((fVar37 * 0.05 + 1.3 + fVar38) * *(float *)(param_1 + 0x4c),
                           ((fVar36 * 0.05 + 1.3) - fVar38) * *(float *)(param_1 + 0x48));
      local_1f0 = CONCAT44(fVar33,fVar32 + param_3 * fVar30);
      fVar49 = (float)FUN_14009045c(5000);
      fVar30 = (float)FUN_14009045c(7000);
      fVar32 = (float)FUN_14009045c(4000);
      uVar18 = FUN_1401b4b80();
      local_210 = 0;
      local_218 = *(char *)(local_1d0[0] + 0x1265);
      local_220 = &local_1e0;
      local_228 = 0.0;
      local_238 = 1.4013e-45;
      local_240 = &local_200;
      local_248 = (float *)&local_1f0;
      local_230 = (-0x14140074 - (int)(fVar32 * -30.0)) +
                  ((int)(fVar49 * -20.0) * 0x100 - (int)(fVar30 * 20.0)) * -0x10000;
      FUN_1402a70d8(uVar18,lVar17,uVar24,uVar20);
      *(undefined4 *)(lVar17 + 0x3c) = 2;
      DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
    }
  }
  if ((psVar16[3] == 0x137e) && (*(char *)(*(longlong *)(param_1 + 8) + 0x1294) == '\x02')) {
    DAT_14040a8ac = DAT_14040a8ac + 1;
    uVar20 = FUN_1400a6ea0();
    uVar20 = FUN_1402a5bcc(uVar20,0x137e,1);
    local_248 = (float *)CONCAT44(local_248._4_4_,0x40800000);
    FUN_1400ad008(*(undefined8 *)(param_1 + 8),&local_1f0,param_1 + 0x48,0x40c00000);
    lVar15 = local_1d0[0];
    fVar49 = (float)(int)((uint)*(byte *)(local_1d0[0] + 0x1265) * -2 + 1) *
             *(float *)(*(longlong *)(param_1 + 8) + 0x12c8);
    lVar17 = *(longlong *)(*(longlong *)(param_1 + 8) + 0x15d0);
    if ((lVar17 != 0) && (1 < *(int *)(lVar17 + 0x174))) {
      if (*(byte *)(local_1d0[0] + 0x1265) == 0) {
        lVar17 = FUN_1400a6e18();
        fVar30 = (float)(*(uint *)(lVar17 + 0x2ec) % 0x2d0) * 0.5;
      }
      else {
        lVar17 = FUN_1400a6e18();
        fVar30 = 360.0 - (float)(*(uint *)(lVar17 + 0x2ec) % 0x2d0) * 0.5;
      }
      fVar49 = fVar49 + fVar30;
    }
    local_1e0 = 0.5;
    local_1dc = 0.5;
    local_200 = *(undefined1 **)(param_1 + 0x48);
    local_1d0[0] = local_1f0;
    uVar18 = FUN_1401b4b80();
    local_210 = 0;
    local_218 = *(char *)(lVar15 + 0x1265);
    local_220 = &local_1e0;
    local_230 = 0xffffffff;
    local_238 = 1.4013e-45;
    local_240 = &local_200;
    local_248 = (float *)local_1d0;
    local_228 = fVar49;
    FUN_1402a70d8(uVar18,uVar20,6);
  }
  uVar28 = 0;
  if ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) == 0) {
    DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
    lVar17 = *(longlong *)(param_1 + 8);
    puVar23 = *(undefined8 **)(lVar17 + 0x1600);
    uVar25 = (*(longlong *)(lVar17 + 0x1608) - (longlong)puVar23) + 7U >> 3;
    if (*(undefined8 **)(lVar17 + 0x1608) < puVar23) {
      uVar25 = uVar28;
    }
    if (uVar25 != 0) {
      do {
        (**(code **)(*(longlong *)*puVar23 + 0xe0))((longlong *)*puVar23,fVar29);
        puVar23 = puVar23 + 1;
        uVar28 = uVar28 + 1;
      } while (uVar28 != uVar25);
    }
  }
  if ((*(uint *)(*(longlong *)(param_1 + 8) + 0x1228) >> 0xc & 1) != 0) {
    uVar20 = FUN_1400a20d8();
    lVar17 = FUN_140278860(uVar20,0xe20);
    if (lVar17 != 0) {
      uVar20 = FUN_1400a6ea0();
      lVar15 = FUN_1402a5bcc(uVar20,0xe20,0);
      if (lVar15 != 0) {
        cVar11 = *(char *)(*(longlong *)(*(longlong *)(param_1 + 8) + 0x15d0) + 0x131);
        if (cVar11 != '\0') {
          fVar31 = -3.0;
        }
        DAT_14040a8ac = DAT_14040a8ac + 0x12;
        lVar19 = FUN_1400a2050();
        uVar26 = *(uint *)(lVar19 + 0x2ec);
        fVar49 = (float)FUN_1400904a4(1000);
        local_1e0 = 0.0;
        local_1dc = 0.0;
        fVar49 = fVar49 * 0.2 + 0.4;
        local_200 = (undefined1 *)CONCAT44(fVar49,fVar49);
        local_1f0 = CONCAT44(*(float *)(*(longlong *)(param_1 + 8) + 0x1234) - 13.0,
                             fVar31 + *(float *)(*(longlong *)(param_1 + 8) + 0x1230));
        uVar1 = *(undefined1 *)(lVar17 + 0x61);
        bVar6 = *(byte *)(lVar17 + 0x60);
        uVar20 = FUN_1401b4b80();
        local_210 = 0;
        local_220 = &local_1e0;
        local_228 = 0.0;
        local_230 = 0xffffff96;
        local_238 = 1.4013e-45;
        local_240 = &local_200;
        local_248 = (float *)&local_1f0;
        local_218 = cVar11;
        FUN_1402a70d8(uVar20,lVar15,(uVar26 / 200 & 1) + (uint)bVar6 + 1,uVar1);
      }
    }
  }
  if ((*(uint *)(*(longlong *)(param_1 + 8) + 0x1228) >> 0xe & 1) != 0) {
    FUN_1400efaa4(param_1);
  }
  FUN_1400f0a8c();
LAB_1400dca18:
  if (param_7 != '\0') {
    uVar20 = FUN_1400a6e18();
    cVar11 = FUN_1400a5fc8(uVar20,0x100);
    if (cVar11 == '\0') {
      FUN_1400e1624(param_1);
    }
  }
  return;
}


