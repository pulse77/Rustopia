
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* Name proposed from Android 4.13 0x1193f30 (high, score 5.96, propagated): caller of
   AvatarRenderer::RenderFrontArm
   A match, not a confirmed fact; verify before relying on it. */

void AvatarRenderer::Render
               (longlong param_1,longlong param_2,float param_3,float param_4,float param_5,
               float *param_6,char param_7,undefined4 *param_8)

{
  int *piVar1;
  uint *puVar2;
  undefined1 uVar3;
  byte bVar4;
  longlong *plVar5;
  undefined8 *puVar6;
  bool bVar7;
  char cVar8;
  char cVar9;
  undefined1 uVar10;
  undefined1 uVar11;
  undefined1 uVar12;
  undefined1 uVar13;
  short sVar14;
  uint uVar15;
  undefined8 uVar16;
  longlong lVar17;
  float *pfVar18;
  longlong lVar19;
  short *psVar20;
  longlong *plVar21;
  longlong *plVar22;
  undefined8 uVar23;
  ulonglong uVar24;
  longlong lVar25;
  undefined4 uVar26;
  longlong *plVar27;
  int iVar28;
  undefined8 *puVar29;
  int iVar30;
  float fVar31;
  float fVar32;
  float fVar33;
  float fVar34;
  float fVar35;
  float fVar36;
  float fVar37;
  float fVar38;
  float fVar39;
  undefined4 uVar40;
  undefined8 extraout_XMM0_Qb;
  undefined4 uVar41;
  float fVar42;
  undefined1 auVar43 [16];
  undefined1 auVar44 [16];
  undefined1 auVar45 [16];
  undefined1 auVar46 [16];
  undefined1 auVar47 [16];
  undefined1 auVar48 [16];
  undefined1 auVar49 [16];
  undefined1 auVar50 [16];
  undefined1 auVar51 [16];
  undefined1 auVar52 [16];
  undefined1 auStack_298 [32];
  undefined8 *puStack_278;
  float *pfStack_270;
  float fStack_268;
  uint uStack_260;
  float fStack_258;
  undefined8 *puStack_250;
  char cStack_248;
  undefined1 uStack_240;
  undefined4 uStack_238;
  undefined4 uStack_230;
  undefined8 uStack_228;
  float fStack_220;
  float fStack_21c;
  undefined1 uStack_218;
  undefined1 uStack_217;
  undefined1 uStack_216;
  undefined1 uStack_215;
  undefined8 uStack_210;
  undefined8 uStack_208;
  longlong *plStack_200;
  undefined4 uStack_1f8;
  longlong lStack_1f0;
  uint uStack_1e8;
  char *pcStack_1e0;
  undefined8 uStack_1d8;
  undefined8 uStack_1d0;
  undefined8 uStack_1c8;
  char *pcStack_1c0;
  undefined8 uStack_1b8;
  undefined8 uStack_1b0;
  undefined8 uStack_1a8;
  char *pcStack_1a0;
  undefined8 uStack_198;
  undefined8 uStack_190;
  undefined8 uStack_188;
  undefined1 uStack_180;
  undefined7 uStack_17f;
  undefined8 uStack_170;
  ulonglong uStack_168;
  undefined1 uStack_140;
  undefined7 uStack_13f;
  undefined8 uStack_130;
  ulonglong uStack_128;
  undefined1 uStack_120;
  undefined7 uStack_11f;
  undefined8 uStack_110;
  ulonglong uStack_108;
  ulonglong uStack_f8;
  
  uStack_f8 = DAT_141a6bc80 ^ (ulonglong)auStack_298;
  uStack_1e8 = 0;
  lStack_1f0 = param_2;
  uVar16 = FUN_1403bb240(param_2,&uStack_180,param_1);
  FUN_1404d3080(uVar16);
  *(longlong *)(param_1 + 0x18) = param_2;
  *(uint *)(param_1 + 0x4c) =
       (*(uint *)(param_2 + 0x250c) >> 0x16 & 1) + (*(uint *)(param_2 + 0x250c) >> 0x14 & 2);
  fVar31 = param_6[1];
  fVar36 = *(float *)(param_2 + 0x2c30);
  *(float *)(param_1 + 0x58) = *param_6 * *(float *)(param_2 + 0x2c2c);
  *(float *)(param_1 + 0x5c) = fVar31 * fVar36;
  fVar31 = (float)FUN_140d5fc10(param_8);
  if (0.0 < fVar31) {
    *(undefined4 *)(param_1 + 0x58) = *param_8;
    *(undefined4 *)(param_1 + 0x5c) = param_8[1];
    lVar17 = FUN_14044f930();
    *(float *)(param_1 + 0x58) = *(float *)(param_1 + 0x58) / *(float *)(lVar17 + 0x28);
    lVar17 = FUN_14044f930();
    *(float *)(param_1 + 0x5c) = *(float *)(param_1 + 0x5c) / *(float *)(lVar17 + 0x2c);
    *(undefined4 *)(param_2 + 0x2c2c) = *(undefined4 *)(param_1 + 0x58);
    *(undefined4 *)(param_2 + 0x2c30) = *(undefined4 *)(param_1 + 0x5c);
  }
  lVar17 = *(longlong *)(param_1 + 0x18);
  if ((*(char *)(lVar17 + 0x2900) != '\0') && (param_5 != 0.0)) {
    return;
  }
  if (*(char *)(lVar17 + 0x2fe0) != '\0') {
    if (((*(longlong *)(lVar17 + 0x2f00) != 0) &&
        (lVar19 = *(longlong *)(*(longlong *)(lVar17 + 0x2f00) + 0x3780), lVar19 != 0)) &&
       (*(char *)(lVar17 + 0x326c) != '\0')) {
      uVar3 = *(undefined1 *)(lVar17 + 0x254e);
      uVar26 = *(undefined4 *)(param_1 + 0x3c);
      FUN_140694e10(lVar19,&plStack_200);
      pfVar18 = (float *)FUN_140696df0(lVar19,&uStack_228);
      fStack_268 = 0.0;
      pfStack_270 = (float *)CONCAT71(pfStack_270._1_7_,uVar3);
      puStack_278 = (undefined8 *)CONCAT44(puStack_278._4_4_,uVar26);
      FUN_14040f760(param_1,*pfVar18 + 16.0);
    }
    uVar16 = FUN_140d56720(&uStack_180);
    FUN_1404d3080(uVar16);
    if (param_7 == '\0') {
      return;
    }
    uVar16 = FUN_140394930();
    cVar8 = FUN_140394fc0(uVar16,0x100);
    if (cVar8 != '\0') {
      return;
    }
    FUN_14040d370(param_1);
    return;
  }
  param_3 = param_3 + *(float *)(lVar17 + 0x2538);
  param_4 = param_4 + *(float *)(lVar17 + 0x253c);
  lVar19 = FUN_1403b9d40(lVar17,1);
  if (((*(short *)(lVar19 + 4) == 0x2aa2) && (*(char *)(lVar17 + 0x30e8) == '\x01')) &&
     (cVar8 = FUN_1403fe360(DAT_141b138c0), cVar8 == '\0')) {
    lVar19 = FUN_14044f930();
    *(undefined1 *)(lVar19 + 0x5c) = 0;
  }
  lVar17 = FUN_1403b9d40(lVar17,1);
  if ((*(short *)(lVar17 + 4) == 0x384e) && (cVar8 = FUN_1403fe360(DAT_141b138c0), cVar8 == '\0')) {
    lVar17 = FUN_14044f930();
    *(undefined1 *)(lVar17 + 0x5c) = 0;
  }
  uVar15 = FUN_1403bba20(param_2);
  if ((uVar15 >> 9 & 1) != 0) {
    plVar21 = *(longlong **)(param_1 + 0x1b8);
    plVar22 = (longlong *)plVar21[1];
    cVar8 = *(char *)((longlong)plVar22 + 0x19);
    plVar5 = plVar21;
    while (cVar8 == '\0') {
      plVar27 = plVar22;
      if (*(int *)((longlong)plVar22 + 0x1c) < 1) {
        plVar22 = plVar22 + 2;
        plVar27 = plVar5;
      }
      plVar22 = (longlong *)*plVar22;
      plVar5 = plVar27;
      cVar8 = *(char *)((longlong)plVar22 + 0x19);
    }
    if (((*(char *)((longlong)plVar5 + 0x19) == '\0') && (*(int *)((longlong)plVar5 + 0x1c) < 2)) &&
       (plVar5 != plVar21)) goto LAB_14040534d;
  }
  lVar17 = FUN_1403b9d40(param_2,1);
  if ((*(short *)(lVar17 + 4) == 0x2aa2) ||
     (lVar17 = FUN_1403b9d40(param_2,1), *(short *)(lVar17 + 2) == 0x384e)) {
    plVar21 = *(longlong **)(param_1 + 0x1b8);
    plVar22 = (longlong *)plVar21[1];
    cVar8 = *(char *)((longlong)plVar22 + 0x19);
    plVar5 = plVar21;
    while (cVar8 == '\0') {
      plVar27 = plVar22;
      if (*(int *)((longlong)plVar22 + 0x1c) < 1) {
        plVar22 = plVar22 + 2;
        plVar27 = plVar5;
      }
      plVar22 = (longlong *)*plVar22;
      plVar5 = plVar27;
      cVar8 = *(char *)((longlong)plVar22 + 0x19);
    }
    if (((*(char *)((longlong)plVar5 + 0x19) == '\0') && (*(int *)((longlong)plVar5 + 0x1c) < 2)) &&
       (plVar5 != plVar21)) goto LAB_14040534d;
    cVar8 = FUN_1403fe360(param_1);
    if (cVar8 != '\0') {
      uVar16 = FUN_140d56720(&uStack_180);
      FUN_1404d3080(uVar16);
    }
  }
  psVar20 = (short *)FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1);
  uVar16 = AvatarRenderObjectCache::Get();
  plVar21 = (longlong *)FUN_140488880(uVar16,psVar20[3]);
  uStack_228 = plVar21;
  uVar16 = AvatarRenderObjectCache::Get();
  uStack_208 = (longlong *)FUN_140488880(uVar16,psVar20[5]);
  lVar17 = FUN_140394930();
  if (((psVar20[3] == 0x1cd8) &&
      (iVar30 = *(int *)(*(longlong *)(param_1 + 0x18) + 0x3284), iVar30 != 0)) &&
     (*(int *)(lVar17 + 0x2fc) < iVar30)) {
    lVar17 = FUN_14046c180();
    FUN_1409d25d0(lVar17 + 0x1a8,0x8c);
    lVar17 = FUN_14046c180();
    FUN_1409d25d0(lVar17 + 0x1a8,0x8d);
    goto LAB_14040534d;
  }
  plVar5 = *(longlong **)(*(longlong *)(param_1 + 0x18) + 0x2f38);
  for (plVar22 = *(longlong **)(*(longlong *)(param_1 + 0x18) + 0x2f30); plVar22 != plVar5;
      plVar22 = plVar22 + 1) {
    plVar21 = (longlong *)*plVar22;
    if ((plVar21 != (longlong *)0x0) &&
       (cVar8 = (**(code **)(*plVar21 + 0x410))(plVar21,*(undefined8 *)(param_1 + 0x18)),
       cVar8 != '\0')) {
      plVar21[3] = *(longlong *)(param_1 + 0x18);
      plVar21[2] = param_1;
      uVar26 = *(undefined4 *)(param_1 + 0x5c);
      *(undefined4 *)(plVar21 + 0x10) = *(undefined4 *)(param_1 + 0x58);
      *(undefined4 *)((longlong)plVar21 + 0x84) = uVar26;
      (**(code **)(*plVar21 + 0x10))(plVar21);
      FUN_141211400();
      fVar31 = (float)FUN_141211400();
      (**(code **)(*plVar21 + 0xf8))(plVar21,fVar31 + param_3 * *(float *)(param_1 + 0x58));
      if (((*(byte *)(plVar21 + 0x12) & 0x80) != 0) &&
         (cVar8 = (**(code **)(*plVar21 + 0x3d8))(plVar21), param_2 = lStack_1f0,
         plVar21 = uStack_228, cVar8 == '\0')) break;
    }
    plVar21 = uStack_228;
    param_2 = lStack_1f0;
  }
  cVar8 = FUN_140668570(psVar20[6]);
  uVar16 = 7;
  cVar9 = '\a';
  uStack_1f8 = 7;
  if (((cVar8 != '\0') && ((*(uint *)(*(longlong *)(param_1 + 0x18) + 0x250c) & 0x10000) == 0)) &&
     ((*(char *)(param_2 + 0x2547) == '\0' && ((psVar20[6] != 0x139c && (param_5 == 0.0)))))) {
    lVar17 = FUN_14046c180();
    plVar22 = (longlong *)FUN_1409d1be0(lVar17 + 0x1a8);
    if (plVar22 != (longlong *)0x0) {
      sVar14 = psVar20[6];
      if (((((sVar14 == 0xaa2) || (sVar14 == 0x136a)) || (sVar14 == 0x136c)) ||
          ((sVar14 == 0x188c || (sVar14 == 0x1f5a)))) || (uVar26 = 4, sVar14 == 0x1f58)) {
        uVar26 = 1;
      }
      *(undefined4 *)((longlong)plVar22 + 0x34) = uVar26;
      fVar32 = (float)FUN_141211400();
      fVar31 = *(float *)(param_1 + 0x58);
      fVar33 = (float)FUN_141211400();
      fVar36 = *(float *)(param_1 + 0x5c);
      sVar14 = psVar20[6];
      if (sVar14 == 0xc2a) {
        cVar9 = '\t';
        uVar16 = 8;
      }
      else if (sVar14 == 0x136a) {
        cVar9 = '\x04';
        uVar16 = 0xc;
      }
      else if (sVar14 == 0x136c) {
        uVar16 = 0xc;
LAB_1404028df:
        cVar9 = '\x06';
      }
      else if (sVar14 == 0x188c) {
        uVar16 = FUN_14081d310();
        uVar23 = FUN_140394930();
        pcStack_1e0 = (char *)0x0;
        uStack_1d8 = 0;
        uStack_1d0 = 0;
        uStack_1c8 = 0;
        pcStack_1e0 = (char *)FUN_140041e90(0x20);
        uStack_1d0 = 0x15;
        uStack_1c8 = 0x1f;
        builtin_strncpy(pcStack_1e0,"game/particles2.rttex",0x16);
        uVar23 = FUN_1403959f0(uVar23,&uStack_140,&pcStack_1e0);
        plVar22 = (longlong *)FUN_140ce11a0(uVar16,uVar23,0);
        if (0xf < uStack_128) {
          if ((0xfff < uStack_128 + 1) &&
             (0x1f < (CONCAT71(uStack_13f,uStack_140) -
                     *(longlong *)(CONCAT71(uStack_13f,uStack_140) + -8)) - 8U)) {
            puStack_278 = (undefined8 *)0x0;
                    /* WARNING: Subroutine does not return */
            FUN_141210df8(0,0,0,0);
          }
          thunk_FUN_14127bc10();
        }
        uStack_130 = 0;
        uStack_128 = 0xf;
        uStack_140 = 0;
        FUN_140ccda00(plVar22,0);
        (**(code **)(*plVar22 + 0x50))(plVar22,0x10,0x10);
        cVar9 = '\x02';
        uVar16 = 1;
      }
      else if (sVar14 == 0x1f5a) {
        uVar16 = FUN_14081d310();
        uVar23 = FUN_140394930();
        pcStack_1c0 = (char *)0x0;
        uStack_1b8 = 0;
        uStack_1b0 = 0;
        uStack_1a8 = 0;
        pcStack_1c0 = (char *)FUN_140041e90(0x20);
        uStack_1b0 = 0x15;
        uStack_1a8 = 0x1f;
        builtin_strncpy(pcStack_1c0,"game/particles2.rttex",0x16);
        uVar23 = FUN_1403959f0(uVar23,&uStack_120,&pcStack_1c0);
        plVar22 = (longlong *)FUN_140ce11a0(uVar16,uVar23,0);
        if (0xf < uStack_108) {
          if ((0xfff < uStack_108 + 1) &&
             (0x1f < (CONCAT71(uStack_11f,uStack_120) -
                     *(longlong *)(CONCAT71(uStack_11f,uStack_120) + -8)) - 8U)) {
            puStack_278 = (undefined8 *)0x0;
                    /* WARNING: Subroutine does not return */
            FUN_141210df8(0,0,0,0);
          }
          thunk_FUN_14127bc10();
        }
        uStack_110 = 0;
        uStack_108 = 0xf;
        uStack_120 = 0;
        FUN_140ccda00(plVar22,0);
        (**(code **)(*plVar22 + 0x50))(plVar22,0x10,0x10);
        cVar9 = '\x04';
        uVar16 = 0xe;
      }
      else if (sVar14 == 0x1f58) {
        uVar16 = FUN_14081d310();
        uVar23 = FUN_140394930();
        pcStack_1a0 = (char *)0x0;
        uStack_198 = 0;
        uStack_190 = 0;
        uStack_188 = 0;
        pcStack_1a0 = (char *)FUN_140041e90(0x20);
        uStack_190 = 0x15;
        uStack_188 = 0x1f;
        builtin_strncpy(pcStack_1a0,"game/particles2.rttex",0x16);
        uVar23 = FUN_1403959f0(uVar23,&uStack_180,&pcStack_1a0);
        plVar22 = (longlong *)FUN_140ce11a0(uVar16,uVar23,0);
        if (0xf < uStack_168) {
          if ((0xfff < uStack_168 + 1) &&
             (0x1f < (CONCAT71(uStack_17f,uStack_180) -
                     *(longlong *)(CONCAT71(uStack_17f,uStack_180) + -8)) - 8U)) {
            puStack_278 = (undefined8 *)0x0;
                    /* WARNING: Subroutine does not return */
            FUN_141210df8(0,0,0,0);
          }
          thunk_FUN_14127bc10();
        }
        uStack_170 = 0;
        uStack_168 = 0xf;
        uStack_180 = 0;
        FUN_140ccda00(plVar22,0);
        (**(code **)(*plVar22 + 0x50))(plVar22,0x10,0x10);
        uVar16 = 0xe;
        goto LAB_1404028df;
      }
      fVar34 = (float)FUN_140d0fa30(100);
      uVar23 = FUN_14044f930();
      uStack_210 = (longlong *)0x0;
      fVar35 = (float)FUN_140d0a480();
      fStack_220 = (float)FUN_140d0a480();
      fStack_220 = fStack_220 * *(float *)(param_1 + 0x58);
      fStack_21c = fVar35 * *(float *)(param_1 + 0x5c);
      uStack_228 = (longlong *)
                   CONCAT44(fVar33 + (param_4 - 24.0) * fVar36,fVar32 + param_3 * fVar31);
      uStack_230 = 2;
      uStack_238 = 0;
      uStack_240 = 0;
      cStack_248 = '\0';
      puStack_250 = &uStack_210;
      fStack_258 = 0.0;
      uStack_260 = 0xffffff80;
      fStack_268 = (float)CONCAT31(fStack_268._1_3_,1);
      pfStack_270 = &fStack_220;
      puStack_278 = &uStack_228;
      FUN_14044ff50(uVar23,plVar22,cVar9 + (0.0 < fVar34),uVar16);
      *(undefined4 *)((longlong)plVar22 + 0x34) = 2;
    }
  }
  plVar5 = *(longlong **)(*(longlong *)(param_1 + 0x18) + 0x2f38);
  for (plVar22 = *(longlong **)(*(longlong *)(param_1 + 0x18) + 0x2f30); plVar22 != plVar5;
      plVar22 = plVar22 + 1) {
    plVar27 = (longlong *)*plVar22;
    cVar8 = (**(code **)(*plVar27 + 0x410))(plVar27,*(undefined8 *)(param_1 + 0x18));
    if (cVar8 != '\0') {
      FUN_141211400();
      fVar31 = (float)FUN_141211400();
      (**(code **)(*plVar27 + 0x100))(plVar27,fVar31 + param_3 * *(float *)(param_1 + 0x58));
      if ((*(byte *)(plVar27 + 0x12) & 0x80) != 0) goto LAB_1404052cb;
    }
  }
  lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1);
  sVar14 = *(short *)(lVar17 + 2);
  for (plVar22 = *(longlong **)(*(longlong *)(param_1 + 0x18) + 0x2f30);
      plVar22 != *(longlong **)(*(longlong *)(param_1 + 0x18) + 0x2f38); plVar22 = plVar22 + 1) {
    plVar5 = (longlong *)*plVar22;
    if (*(int *)((longlong)plVar5 + 0x24) == 0x2740) {
      cVar8 = (**(code **)(*plVar5 + 0x440))(plVar5);
      if ((cVar8 != '\0') && (sVar14 == 0x2740)) {
        FUN_1403fd0c0(param_1,param_5);
        RenderTacticalStealthEspionageDevice(param_1);
        goto LAB_14040534d;
      }
      break;
    }
  }
  if ((*(longlong *)(lStack_1f0 + 0x2f00) == 0) && ((*(uint *)(lStack_1f0 + 0x2514) & 0x400) != 0))
  {
    FUN_1403fd0c0(param_1,param_5);
    lVar17 = *(longlong *)(param_1 + 0x18);
    fVar36 = (float)FUN_141211400();
    fVar31 = *(float *)(param_1 + 0x58);
    FUN_141211400();
    if ((lVar17 != 0) && (lVar17 = FUN_1403b9d40(lVar17,1), *(short *)(lVar17 + 0x10) == 0x28ac)) {
      puVar6 = *(undefined8 **)(*(longlong *)(param_1 + 0x18) + 0x2f38);
      for (puVar29 = *(undefined8 **)(*(longlong *)(param_1 + 0x18) + 0x2f30); puVar29 != puVar6;
          puVar29 = puVar29 + 1) {
        (**(code **)(*(longlong *)*puVar29 + 400))
                  ((longlong *)*puVar29,*(undefined8 *)(param_1 + 0x18));
      }
      lVar17 = *(longlong *)(param_1 + 0x18);
      if (*(longlong *)(lVar17 + 0x2f30) != *(longlong *)(lVar17 + 0x2f38)) {
        *(longlong *)(lVar17 + 0x2f38) = *(longlong *)(lVar17 + 0x2f30);
      }
      uVar16 = AvatarRenderObjectCache::Get();
      uStack_228 = (longlong *)FUN_140488880(uVar16,0x28ad);
      if (uStack_228 != (longlong *)0x0) {
        puVar2 = (uint *)(*(longlong *)(param_1 + 0x18) + 0x2f48);
        *puVar2 = *puVar2 | *(uint *)(uStack_228 + 0x12);
        lVar17 = *(longlong *)(param_1 + 0x18);
        puVar6 = *(undefined8 **)(lVar17 + 0x2f38);
        if (puVar6 == *(undefined8 **)(lVar17 + 0x2f40)) {
          FUN_1403a46d0(lVar17 + 0x2f30,puVar6,&uStack_228);
        }
        else {
          *puVar6 = uStack_228;
          *(longlong *)(lVar17 + 0x2f38) = *(longlong *)(lVar17 + 0x2f38) + 8;
        }
        plVar21 = uStack_228;
        uStack_228[3] = *(longlong *)(param_1 + 0x18);
        uStack_228[2] = param_1;
        uVar26 = *(undefined4 *)(param_1 + 0x5c);
        *(undefined4 *)(uStack_228 + 0x10) = *(undefined4 *)(param_1 + 0x58);
        *(undefined4 *)((longlong)uStack_228 + 0x84) = uVar26;
        (**(code **)(*uStack_228 + 0x10))(uStack_228);
        (**(code **)(*plVar21 + 0x100))(plVar21,fVar36 + param_3 * fVar31);
      }
    }
    goto LAB_14040534d;
  }
  if (2 < *(int *)(param_1 + 0x4c)) {
    FUN_140418730(param_1,param_3);
    goto LAB_1404052cb;
  }
  lVar17 = *(longlong *)(param_1 + 0x18);
  uVar15 = *(uint *)(lVar17 + 0x2510);
  if ((((uVar15 >> 0x16 & 1) == 0) && ((uVar15 >> 0x17 & 1) == 0)) && ((uVar15 >> 0x18 & 1) == 0)) {
    if ((*(byte *)(lVar17 + 0x2514) & 0x80) == 0) {
      if ((psVar20[4] == 0x10a4) || (psVar20[4] == 0x10c0)) {
        FUN_14041b760(param_1,param_3);
      }
      else if (((psVar20[2] == 0x3068) && ((*(uint *)(lVar17 + 0x250c) & 0x10000) == 0)) &&
              ((*(char *)(lVar17 + 0x2701) == '\0' &&
               ((cVar8 = FUN_1403f9770(), cVar8 == '\0' &&
                (cVar8 = FUN_1403dfa20(*(undefined8 *)(param_1 + 0x18),0), cVar8 == '\0')))))) {
        RenderInOldSockKangaroo(param_1,param_3);
      }
      else {
        if ((psVar20[1] == 0x6f4) &&
           ((*(uint *)(*(longlong *)(param_1 + 0x18) + 0x250c) & 0x10000) == 0)) {
          FUN_140418fb0(param_1,param_3);
          uVar16 = FUN_140d56720(&uStack_180);
          FUN_1404d3080(uVar16);
          if (param_7 != '\0') {
            uVar16 = FUN_140394930();
            cVar8 = FUN_140394fc0(uVar16,0x100);
            if (cVar8 == '\0') {
              FUN_14040d370(param_1);
            }
          }
          if (*psVar20 == 0x340c) {
            lVar17 = *(longlong *)(param_1 + 0x18);
            fVar36 = (float)FUN_141211400();
            bVar4 = *(byte *)(lVar17 + 0x254e);
            fVar31 = *(float *)(param_1 + 0x58);
            FUN_141211400();
            uVar15 = *(uint *)(lVar17 + 0x250c);
            for (plVar21 = *(longlong **)(lVar17 + 0x2f30);
                plVar21 != *(longlong **)(lVar17 + 0x2f38); plVar21 = plVar21 + 1) {
              plVar22 = (longlong *)*plVar21;
              if (*(int *)((longlong)plVar22 + 0x24) == 0x340c) {
                cVar8 = (**(code **)(*plVar22 + 0x208))(plVar22);
                if ((cVar8 != '\0') || ((uVar15 & 0x10000) == 0)) {
                  (**(code **)(*plVar22 + 0x108))
                            (plVar22,fVar36 + ((param_3 + 8.0) -
                                              (float)(((uint)bVar4 + (uint)bVar4 * 4) * 4)) * fVar31
                            );
                }
                break;
              }
            }
          }
          goto LAB_14040534d;
        }
        if ((*(char *)(*(longlong *)(param_1 + 0x18) + 0x2620) == '\n') &&
           ((((sVar14 = psVar20[6], sVar14 == 0x48e || (sVar14 == 0x68a)) || (sVar14 == 0x7b2)) ||
            (((sVar14 == 0xa52 || (*psVar20 == 0x12d4)) || (sVar14 == 0x239a)))))) {
          lVar17 = FUN_14046c180();
          sVar14 = FUN_140ed6340(*(undefined8 *)(lVar17 + 8));
          if ((sVar14 != 9) || (*psVar20 == 0x12d4)) {
LAB_140402f24:
            uVar16 = FUN_140d56720(&uStack_180);
            FUN_1404d3080(uVar16);
            goto LAB_14040534d;
          }
        }
        if (*(char *)(*(longlong *)(param_1 + 0x18) + 0x2620) == '\n') {
          lVar17 = FUN_14046c180();
          sVar14 = FUN_140ed6340(*(undefined8 *)(lVar17 + 8));
          if (sVar14 != 9) {
            plVar5 = *(longlong **)(*(longlong *)(param_1 + 0x18) + 0x2f38);
            for (plVar22 = *(longlong **)(*(longlong *)(param_1 + 0x18) + 0x2f30); plVar22 != plVar5
                ; plVar22 = plVar22 + 1) {
              plVar27 = (longlong *)*plVar22;
              if ((plVar27 != (longlong *)0x0) &&
                 (cVar8 = (**(code **)(*plVar27 + 0x218))(plVar27,*(undefined8 *)(param_1 + 0x18)),
                 cVar8 != '\0')) goto LAB_140402f24;
            }
          }
        }
        if ((*(char *)(*(longlong *)(param_1 + 0x18) + 0x2620) == '\x0e') &&
           (cVar8 = FUN_1403f9810(), cVar8 != '\0')) {
          puStack_278 = (undefined8 *)
                        CONCAT44(puStack_278._4_4_,
                                 *(undefined4 *)(*(longlong *)(param_1 + 0x18) + 0x2540));
          FUN_1404178e0(param_1,param_3);
        }
        else {
          if (*(char *)(*(longlong *)(param_1 + 0x18) + 0x2701) == '\0') {
            FUN_1403fd0c0(param_1,param_5);
            lVar17 = *(longlong *)(param_1 + 0x18);
            cVar8 = *(char *)(lVar17 + 0x254e);
            fVar36 = (float)FUN_141211400();
            fVar36 = fVar36 + param_3 * *(float *)(param_1 + 0x58);
            fVar31 = *(float *)(param_1 + 0x5c);
            uVar16 = FUN_141211400();
            uVar26 = (undefined4)((ulonglong)uVar16 >> 0x20);
            uVar40 = (undefined4)extraout_XMM0_Qb;
            uVar41 = (undefined4)((ulonglong)extraout_XMM0_Qb >> 0x20);
            fVar32 = (float)uVar16 + param_4 * fVar31;
            sVar14 = psVar20[3];
            if (((((sVar14 + 0xdfa0U & 0xfff9) == 0) && (sVar14 != 0x2064)) || (sVar14 == 0x2064))
               && (((*(uint *)(lVar17 + 0x250c) & 0x10000) == 0 && (psVar20[1] != 0x13e0)))) {
              fVar32 = fVar32 - fVar31 * 5.0;
            }
            fVar33 = *(float *)(lVar17 + 0x2690);
            if (*(float *)(lVar17 + 0x2698) <= *(float *)(lVar17 + 0x2690)) {
              fVar33 = *(float *)(lVar17 + 0x2698);
            }
            fVar34 = 0.0;
            if (fVar33 <= 0.0) {
              fVar34 = fVar33;
            }
            fVar34 = fVar34 * fVar31;
            if (((sVar14 == 0x24fe) || (sVar14 == 0x2808)) || (sVar14 == 0x2908)) {
              fVar34 = 0.0;
            }
            if ((psVar20[2] == 0xd88) && (psVar20[3] == 0x28fc)) {
              fVar32 = fVar32 + *(float *)(param_1 + 0x5c) * 4.0;
            }
            if (((*(uint *)(lVar17 + 0x250c) & 0x10000) == 0) &&
               (uVar24 = FUN_1403bba20(lVar17), (uVar24 & 1) == 0)) {
              cVar9 = FUN_140667ca0(psVar20[3]);
              if ((cVar9 != '\0') ||
                 ((plVar21 != (longlong *)0x0 &&
                  (cVar9 = (**(code **)(*plVar21 + 0x270))(plVar21,*(undefined8 *)(param_1 + 0x18)),
                  cVar9 != '\0')))) {
                sVar14 = psVar20[3];
                if ((sVar14 == 0x18c2) || ((sVar14 == 0x1bea || (sVar14 == 0x1f28)))) {
                  fVar34 = fVar34 - *(float *)(param_1 + 0x5c) * 3.0;
                }
                else {
                  fVar34 = fVar34 + -0.5;
                }
                goto LAB_1404033b7;
              }
              sVar14 = psVar20[3];
              if ((sVar14 + 0xdd3eU & 0xfff9) == 0) {
                fVar34 = *(float *)(param_1 + 0x5c) + *(float *)(param_1 + 0x5c);
                fVar32 = fVar32 - fVar34;
              }
              else if (sVar14 == 0x18e8) {
                fVar34 = *(float *)(param_1 + 0x5c) * 3.0;
                fVar32 = fVar32 - fVar34;
              }
              else if (sVar14 == 0x1f0e) {
                fVar34 = fVar34 + *(float *)(param_1 + 0x5c) * 3.0;
                fVar32 = fVar32 - fVar34;
              }
              else if ((((sVar14 == 0x1c80) || (sVar14 == 0x1c82)) || (sVar14 == 0x1eee)) ||
                      (sVar14 == 0x22f8)) {
                fVar34 = fVar34 + *(float *)(param_1 + 0x5c) * 4.0;
                fVar32 = fVar32 - fVar34;
              }
              else if ((sVar14 == 0x1f52) || (sVar14 = psVar20[3], sVar14 == 0x234a)) {
                fVar34 = fVar34 - *(float *)(param_1 + 0x5c);
                fVar32 = fVar32 - fVar34;
              }
              else if (sVar14 == 0x1cd8) {
                if (psVar20[2] != 0xd88) {
                  fVar34 = fVar34 + *(float *)(param_1 + 0x5c) * 6.0;
                  fVar32 = fVar32 - fVar34;
                }
              }
              else {
                if (sVar14 == 0x2f8) {
                  fVar34 = fVar34 + -2.0;
                }
                else if (sVar14 != 0x29ac) {
                  if (((sVar14 == 0x2fe) || (sVar14 == 0x4fa)) ||
                     ((sVar14 == 0x62e ||
                      (((sVar14 == 0x950 || (sVar14 == 0x95a)) ||
                       (sVar14 = psVar20[3], sVar14 == 0x10a6)))))) {
                    fVar32 = fVar32 + *(float *)(param_1 + 0x5c);
                    fVar34 = fVar34 + -1.0;
                  }
                  else if ((sVar14 + 0xdd04U & 0xfffd) == 0) {
                    fVar34 = fVar34 + 2.0;
                  }
                  else if (((sVar14 + 0xdfa0U & 0xfff9) == 0) &&
                          ((*(uint *)(*(longlong *)(param_1 + 0x18) + 0x250c) & 0x10000) == 0)) {
                    fVar34 = fVar34 + 8.0;
                  }
                  goto LAB_1404033bc;
                }
LAB_1404033b7:
                fVar32 = fVar32 + fVar34;
              }
            }
LAB_1404033bc:
            uVar24 = FUN_1403bba20(*(undefined8 *)(param_1 + 0x18));
            if (((uVar24 & 1) == 0) && (psVar20[3] == 0x1b46)) {
              if ((*(uint *)(*(longlong *)(param_1 + 0x18) + 0x250c) & 0x10000) == 0) {
                fVar31 = 4.0;
              }
              else {
                fVar31 = 0.0;
              }
              fVar32 = fVar32 - fVar31 * *(float *)(param_1 + 0x5c);
            }
            pfStack_270._0_1_ = cVar8;
            puStack_278._0_4_ = (float)*(undefined4 *)(param_1 + 0x3c);
            RenderBackpack(param_1,fVar36);
            uVar16 = FUN_140661970();
            plStack_200 = (longlong *)FUN_140095940(uVar16,psVar20[8]);
            uStack_260._0_1_ = 1;
            fStack_268 = (float)((uint)fStack_268 & 0xffffff00);
            puStack_278._0_4_ = *(float *)(param_1 + 0x3c);
            pfStack_270._0_1_ = cVar8;
            RenderChestItem(param_1,fVar36);
            puStack_278._0_4_ = *(float *)(param_1 + 0x3c);
            pfStack_270._0_1_ = cVar8;
            FUN_14040ad50(param_1,fVar36);
            puStack_278 = (undefined8 *)CONCAT44(puStack_278._4_4_,*(undefined4 *)(param_1 + 0x3c));
            pfStack_270._0_1_ = cVar8;
            FUN_14040a460(param_1,fVar36);
            uVar16 = FUN_140661970();
            uStack_210 = (longlong *)FUN_140095940(uVar16,psVar20[1]);
            lVar17 = *(longlong *)(param_1 + 0x18);
            uStack_218 = *(char *)(lVar17 + 0x2620) == '\t';
            uStack_217 = *(int *)(lVar17 + 0x25b4) == 0x18;
            uStack_216 = *(int *)(lVar17 + 0x25b4) == 0;
            uStack_215 = *(char *)(lVar17 + 0x2620) == '\b';
            uVar3 = *(undefined1 *)(lVar17 + 0x250e);
            if ((uStack_210 == (longlong *)0x0) || ((int)uStack_210[0xb] != 8)) {
              uVar11 = 0;
            }
            else {
              uVar11 = 1;
            }
            uVar10 = FUN_1403fa060(lVar17);
            puStack_250 = (undefined8 *)CONCAT71(puStack_250._1_7_,uStack_218);
            fStack_258 = (float)CONCAT31(fStack_258._1_3_,uStack_217);
            uStack_260 = CONCAT31(uStack_260._1_3_,uStack_216);
            fStack_268 = (float)CONCAT31(fStack_268._1_3_,uStack_215);
            pfStack_270 = (float *)(CONCAT71(pfStack_270._1_7_,uVar3) & 0xffffffffffffff01);
            puStack_278 = (undefined8 *)CONCAT71(puStack_278._1_7_,uVar11);
            cVar9 = FUN_1403fd5e0(param_1,*(char *)(*(longlong *)(param_1 + 0x18) + 0x2620) ==
                                          '\x1e',uVar10,uStack_210 != (longlong *)0x0);
            if (cVar9 != '\0') {
              uStack_260 = CONCAT31(uStack_260._1_3_,cVar8);
              fStack_268 = *(float *)(*(longlong *)(param_1 + 0x18) + 0x26a0);
              pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,(uint)(ushort)psVar20[5]);
              puStack_278 = (undefined8 *)
                            CONCAT44(puStack_278._4_4_,*(undefined4 *)(param_1 + 0x3c));
              RenderBackArm(param_1,fVar36);
            }
            puStack_278 = (undefined8 *)CONCAT71(puStack_278._1_7_,cVar8);
            FUN_14040d6e0(param_1,fVar36);
            uVar16 = FUN_140661970();
            lVar17 = FUN_140095940(uVar16,psVar20[4]);
            if (*(int *)(lVar17 + 0x58) == 0xd) {
              pfStack_270 = (float *)CONCAT71(pfStack_270._1_7_,cVar8);
              puStack_278 = (undefined8 *)
                            CONCAT44(puStack_278._4_4_,*(undefined4 *)(param_1 + 0x3c));
              FUN_1404102a0(param_1,fVar36);
            }
            if ((*(uint *)(*(longlong *)(param_1 + 0x18) + 0x250c) & 0x10000) == 0) {
              fStack_268 = param_5;
LAB_14040360f:
              pfStack_270 = (float *)CONCAT71(pfStack_270._1_7_,cVar8);
              puStack_278 = (undefined8 *)
                            CONCAT44(puStack_278._4_4_,*(undefined4 *)(param_1 + 0x3c));
              FUN_14040f760(param_1,fVar36);
            }
            else if (*(int *)(param_1 + 0x44) == 0) {
              fStack_268 = 0.0;
              goto LAB_14040360f;
            }
            if ((psVar20[3] == 0) || (psVar20[3] == 0x2b04)) {
              uVar16 = 0;
            }
            else {
              uVar16 = 1;
            }
            cVar9 = IsAVehicle(uVar16);
            if (((((cVar9 == '\0') &&
                  ((plVar22 = uStack_208, plVar21 == (longlong *)0x0 ||
                   (cVar9 = (**(code **)(*plVar21 + 0x240))(plVar21,*(undefined8 *)(param_1 + 0x18))
                   , plVar22 = uStack_208, cVar9 == '\0')))) ||
                 (cVar9 = FUN_140669890(psVar20[3]), plVar22 = uStack_208, cVar9 != '\0')) ||
                ((plVar21 != (longlong *)0x0 &&
                 ((cVar9 = (**(code **)(*plVar21 + 0x280))(plVar21,*(undefined8 *)(param_1 + 0x18)),
                  plVar22 = uStack_208, cVar9 != '\0' ||
                  (cVar9 = (**(code **)(*plVar21 + 0x290))(plVar21,*(undefined8 *)(param_1 + 0x18)),
                  plVar22 = uStack_208, cVar9 != '\0')))))) ||
               (((plVar22 = uStack_208, uStack_208 != (longlong *)0x0 &&
                 (cVar9 = (**(code **)(*uStack_208 + 0x290))
                                    (uStack_208,*(undefined8 *)(param_1 + 0x18)), cVar9 != '\0')) ||
                (((((((sVar14 = psVar20[3], sVar14 == 0xc02 || (sVar14 == 0x1048)) ||
                     (sVar14 == 0x139e)) || ((sVar14 == 0x145c || (sVar14 == 0x1214)))) ||
                   (sVar14 == 0x1b54)) || ((sVar14 == 0x24e2 || (sVar14 == 0x25b2)))) ||
                 (cVar9 = FUN_140669d60(psVar20[5]), cVar9 != '\0')))))) {
              cVar9 = FUN_140668ae0(psVar20[3]);
              if (cVar9 == '\0') {
                if (((psVar20[3] == 0x2896) && ((psVar20[2] == 0x1896 || (psVar20[2] == 0xd88)))) &&
                   ((plVar21 == (longlong *)0x0 ||
                    (cVar9 = (**(code **)(*plVar21 + 0x2a8))
                                       (plVar21,*(undefined8 *)(param_1 + 0x18)), cVar9 != '\0'))))
                {
                  uStack_260 = 0xffffffff;
                  fStack_268 = (float)CONCAT31(fStack_268._1_3_,cVar8);
                  pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,param_5);
                  puStack_278 = (undefined8 *)
                                CONCAT44(puStack_278._4_4_,*(undefined4 *)(param_1 + 0x3c));
                  RenderPants(param_1,fVar36);
                }
                fStack_258 = (float)((uint)fStack_258 & 0xffffff00);
                uStack_260 = CONCAT31(uStack_260._1_3_,cVar8);
                fStack_268 = *(float *)(param_1 + 0x3c);
                pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,*(undefined4 *)(param_1 + 0x38));
                puStack_278 = (undefined8 *)CONCAT44(puStack_278._4_4_,fVar34);
                RenderShoes(param_1,fVar36);
              }
              sVar14 = psVar20[3];
              if ((sVar14 != 0xc9e) && (sVar14 != 0x1eee)) {
                if (sVar14 == 0x25b2) {
                  fStack_258 = (float)((uint)fStack_258 & 0xffffff00);
                  uStack_260 = CONCAT31(uStack_260._1_3_,cVar8);
                  fStack_268 = *(float *)(param_1 + 0x3c);
                  pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,*(undefined4 *)(param_1 + 0x38))
                  ;
                  puStack_278 = (undefined8 *)CONCAT44(puStack_278._4_4_,fVar34);
                  RenderShoes(param_1,fVar36);
                }
                if (((psVar20[3] != 0x2896) || ((psVar20[2] != 0x1896 && (psVar20[2] != 0xd88)))) &&
                   ((plVar21 == (longlong *)0x0 ||
                    (cVar9 = (**(code **)(*plVar21 + 0x2a8))
                                       (plVar21,*(undefined8 *)(param_1 + 0x18)), cVar9 != '\0'))))
                {
                  uStack_260 = 0xffffffff;
                  fStack_268 = (float)CONCAT31(fStack_268._1_3_,cVar8);
                  pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,param_5);
                  puStack_278 = (undefined8 *)
                                CONCAT44(puStack_278._4_4_,*(undefined4 *)(param_1 + 0x3c));
                  RenderPants(param_1,fVar36);
                }
              }
              cVar9 = FUN_140668ae0(psVar20[3]);
              if (cVar9 != '\0') {
                fStack_258 = (float)((uint)fStack_258 & 0xffffff00);
                uStack_260 = CONCAT31(uStack_260._1_3_,cVar8);
                fStack_268 = *(float *)(param_1 + 0x3c);
                pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,*(undefined4 *)(param_1 + 0x38));
                puStack_278 = (undefined8 *)CONCAT44(puStack_278._4_4_,fVar34);
                RenderShoes(param_1,fVar36);
              }
              cVar9 = FUN_140669d60(psVar20[5]);
              if (((cVar9 != '\0') ||
                  ((plVar21 != (longlong *)0x0 &&
                   (cVar9 = (**(code **)(*plVar21 + 0x290))(plVar21,*(undefined8 *)(param_1 + 0x18))
                   , cVar9 != '\0')))) ||
                 ((plVar22 != (longlong *)0x0 &&
                  (cVar9 = (**(code **)(*plVar22 + 0x290))(plVar22,*(undefined8 *)(param_1 + 0x18)),
                  cVar9 != '\0')))) {
                fStack_258 = (float)((uint)fStack_258 & 0xffffff00);
                uStack_260 = CONCAT31(uStack_260._1_3_,cVar8);
                fStack_268 = *(float *)(param_1 + 0x3c);
                pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,*(undefined4 *)(param_1 + 0x38));
                puStack_278 = (undefined8 *)CONCAT44(puStack_278._4_4_,fVar34);
                RenderShoes(param_1,fVar36);
              }
            }
            if (psVar20[3] == 0x2b04) {
              uStack_260 = 0xffffffff;
              fStack_268 = (float)CONCAT31(fStack_268._1_3_,cVar8);
              pfStack_270._0_4_ = param_5;
              puStack_278._0_4_ = (float)*(undefined4 *)(param_1 + 0x3c);
              RenderPants(param_1,fVar36);
              fStack_258 = (float)((uint)fStack_258 & 0xffffff00);
              uStack_260 = CONCAT31(uStack_260._1_3_,cVar8);
              fStack_268 = *(float *)(param_1 + 0x3c);
              pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,*(undefined4 *)(param_1 + 0x38));
              puStack_278 = (undefined8 *)CONCAT44(puStack_278._4_4_,fVar34);
              RenderShoes(param_1,fVar36);
            }
            sVar14 = psVar20[3];
            if ((((sVar14 == 0x315c) || (sVar14 == 0x354c)) || (sVar14 == 0x336a)) ||
               ((sVar14 == 0x3600 || (sVar14 == 0x3602)))) {
              fStack_258 = (float)((uint)fStack_258 & 0xffffff00);
              uStack_260 = CONCAT31(uStack_260._1_3_,cVar8);
              fStack_268 = *(float *)(param_1 + 0x3c);
              pfStack_270._0_4_ = (float)*(undefined4 *)(param_1 + 0x38);
              puStack_278._0_4_ = fVar34;
              RenderShoes(param_1,fVar36);
              uStack_260 = 0xffffffff;
              fStack_268 = (float)CONCAT31(fStack_268._1_3_,cVar8);
              pfStack_270._0_4_ = param_5;
              puStack_278._0_4_ = *(float *)(param_1 + 0x3c);
              RenderPants(param_1,fVar36);
              fStack_258 = (float)((uint)fStack_258 & 0xffffff00);
              uStack_260 = CONCAT31(uStack_260._1_3_,cVar8);
              fStack_268 = *(float *)(param_1 + 0x3c);
              pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,*(undefined4 *)(param_1 + 0x38));
              puStack_278 = (undefined8 *)CONCAT44(puStack_278._4_4_,fVar34);
              FUN_14041c580(param_1,fVar36);
            }
            fStack_268 = (float)CONCAT31(fStack_268._1_3_,cVar8);
            pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,*(undefined4 *)(param_1 + 0x3c));
            puStack_278._0_4_ = (float)*(undefined4 *)(param_1 + 0x38);
            FUN_14041bfc0(param_1,fVar36);
            pfStack_270 = (float *)CONCAT71(pfStack_270._1_7_,cVar8);
            puStack_278 = (undefined8 *)CONCAT44(puStack_278._4_4_,*(undefined4 *)(param_1 + 0x3c));
            FUN_140414c60(param_1,fVar36);
            cVar9 = FUN_140667ca0(psVar20[3]);
            if (((cVar9 == '\0') &&
                ((plVar21 == (longlong *)0x0 ||
                 (cVar9 = (**(code **)(*plVar21 + 0x270))(plVar21,*(undefined8 *)(param_1 + 0x18)),
                 cVar9 == '\0')))) || (psVar20[3] == 0x3f4)) {
              sVar14 = psVar20[3];
              if (((((sVar14 == 0x3f4) || (sVar14 == 0x1de6)) ||
                   (cVar9 = FUN_140667c70(sVar14), cVar9 != '\0')) ||
                  ((plVar21 != (longlong *)0x0 &&
                   ((cVar9 = (**(code **)(*plVar21 + 600))(plVar21,*(undefined8 *)(param_1 + 0x18)),
                    cVar9 != '\0' ||
                    (cVar9 = (**(code **)(*plVar21 + 0x248))
                                       (plVar21,*(undefined8 *)(param_1 + 0x18)), cVar9 != '\0')))))
                  ) || (cVar9 = FUN_140667cf0(psVar20[3]), cVar9 != '\0')) {
                iVar30 = 0;
                uVar15 = 2;
                sVar14 = psVar20[3];
                if ((sVar14 == 0xecc) || (sVar14 == 0x23ae)) {
                  iVar30 = 1;
                  uVar15 = 3;
                }
                else if (sVar14 == 0x1de6) {
                  uVar15 = 0xffffffff;
                }
                if ((plVar21 == (longlong *)0x0) ||
                   (cVar9 = (**(code **)(*plVar21 + 0x2a8))(plVar21,*(undefined8 *)(param_1 + 0x18))
                   , cVar9 != '\0')) {
                  fStack_268 = (float)CONCAT31(fStack_268._1_3_,cVar8);
                  pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,param_5);
                  puStack_278 = (undefined8 *)
                                CONCAT44(puStack_278._4_4_,*(undefined4 *)(param_1 + 0x3c));
                  uStack_260 = uVar15;
                  RenderPants(param_1,fVar36,(float)iVar30 + fVar32,psVar20[2]);
                }
                cVar9 = FUN_140668ae0(psVar20[3]);
                if (cVar9 == '\0') {
                  fStack_258 = (float)((uint)fStack_258 & 0xffffff00);
                  uStack_260 = CONCAT31(uStack_260._1_3_,cVar8);
                  fStack_268 = *(float *)(param_1 + 0x3c);
                  pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,*(undefined4 *)(param_1 + 0x38))
                  ;
                  puStack_278 = (undefined8 *)CONCAT44(puStack_278._4_4_,fVar34);
                  RenderShoes(param_1,fVar36);
                }
                sVar14 = psVar20[3];
                if ((((sVar14 != 0xecc) && (sVar14 != 0x23ae)) && (sVar14 != 0x1de6)) &&
                   ((plVar21 == (longlong *)0x0 ||
                    (cVar9 = (**(code **)(*plVar21 + 0x2a8))
                                       (plVar21,*(undefined8 *)(param_1 + 0x18)), cVar9 != '\0'))))
                {
                  auVar51._4_4_ = uVar26;
                  auVar51._0_4_ = fVar32;
                  auVar51._8_4_ = uVar40;
                  auVar51._12_4_ = uVar41;
                  auVar52._4_12_ = auVar51._4_12_;
                  auVar52._0_4_ = fVar32 + 1.0;
                  uStack_260 = 1;
                  fStack_268 = (float)CONCAT31(fStack_268._1_3_,cVar8);
                  pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,param_5);
                  puStack_278 = (undefined8 *)
                                CONCAT44(puStack_278._4_4_,*(undefined4 *)(param_1 + 0x3c));
                  RenderPants(param_1,fVar36,auVar52._0_8_,psVar20[2]);
                }
                if (psVar20[3] != 0x2a8a) goto LAB_1404047fb;
                puStack_278 = (undefined8 *)CONCAT71(puStack_278._1_7_,cVar8);
                FUN_14040d6e0(param_1,fVar36);
                uVar16 = FUN_140661970();
                lVar17 = FUN_140095940(uVar16,psVar20[4]);
                if (*(int *)(lVar17 + 0x58) == 0xd) {
                  pfStack_270 = (float *)CONCAT71(pfStack_270._1_7_,cVar8);
                  puStack_278 = (undefined8 *)
                                CONCAT44(puStack_278._4_4_,*(undefined4 *)(param_1 + 0x3c));
                  FUN_1404102a0(param_1,fVar36);
                }
                if ((*(uint *)(*(longlong *)(param_1 + 0x18) + 0x250c) & 0x10000) == 0) {
                  fStack_268 = param_5;
LAB_1404047b0:
                  pfStack_270 = (float *)CONCAT71(pfStack_270._1_7_,cVar8);
                  puStack_278 = (undefined8 *)
                                CONCAT44(puStack_278._4_4_,*(undefined4 *)(param_1 + 0x3c));
                  FUN_14040f760(param_1,fVar36);
                }
                else if (*(int *)(param_1 + 0x44) == 0) {
                  fStack_268 = 0.0;
                  goto LAB_1404047b0;
                }
                fStack_268 = (float)CONCAT31(fStack_268._1_3_,cVar8);
                pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,*(undefined4 *)(param_1 + 0x3c));
                puStack_278 = (undefined8 *)
                              CONCAT44(puStack_278._4_4_,*(undefined4 *)(param_1 + 0x38));
                FUN_14041bfc0(param_1,fVar36);
                goto LAB_1404047fb;
              }
              cVar9 = FUN_1406686a0(psVar20[3]);
              if ((cVar9 != '\0') ||
                 (((plVar21 != (longlong *)0x0 &&
                   (cVar9 = (**(code **)(*plVar21 + 0x260))(plVar21,*(undefined8 *)(param_1 + 0x18))
                   , cVar9 != '\0')) &&
                  (cVar9 = (**(code **)(*plVar21 + 0x2a8))(plVar21,*(undefined8 *)(param_1 + 0x18)),
                  cVar9 != '\0')))) {
                pfVar18 = (float *)(*(longlong *)(param_1 + 0x18) + 0x2690);
                uStack_260 = (*pfVar18 <= -0.5 && *pfVar18 != -0.5) + 2;
                auVar49._4_4_ = uVar26;
                auVar49._0_4_ = fVar32;
                auVar49._8_4_ = uVar40;
                auVar49._12_4_ = uVar41;
                auVar50._4_12_ = auVar49._4_12_;
                auVar50._0_4_ = fVar32 + 1.0;
                fStack_268 = (float)CONCAT31(fStack_268._1_3_,cVar8);
                pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,param_5);
                puStack_278 = (undefined8 *)
                              CONCAT44(puStack_278._4_4_,*(undefined4 *)(param_1 + 0x3c));
                RenderPants(param_1,fVar36,auVar50._0_8_,psVar20[2]);
                cVar9 = FUN_140668ae0(psVar20[3]);
                if (cVar9 == '\0') {
                  fStack_258 = (float)((uint)fStack_258 & 0xffffff00);
                  uStack_260 = CONCAT31(uStack_260._1_3_,cVar8);
                  fStack_268 = *(float *)(param_1 + 0x3c);
                  pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,*(undefined4 *)(param_1 + 0x38))
                  ;
                  puStack_278 = (undefined8 *)CONCAT44(puStack_278._4_4_,fVar34);
                  RenderShoes(param_1,fVar36);
                }
                goto LAB_1404047fb;
              }
              cVar9 = FUN_140667c20(psVar20[3]);
              if (((cVar9 != '\0') ||
                  (((plVar21 != (longlong *)0x0 &&
                    (cVar9 = (**(code **)(*plVar21 + 0x238))
                                       (plVar21,*(undefined8 *)(param_1 + 0x18)), cVar9 != '\0')) ||
                   (sVar14 = psVar20[3], sVar14 == 0x2f8)))) ||
                 ((sVar14 == 0xc02 || (sVar14 == 0x1ee4)))) {
                lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1);
                if (((((*(short *)(lVar17 + 4) == 0xd88) &&
                      ((lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                       *(short *)(lVar17 + 6) != 0xc9e &&
                       (lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                       *(short *)(lVar17 + 6) != 0x1b54)))) &&
                     ((((lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                        *(short *)(lVar17 + 6) != 0x1360 &&
                        (((lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                          *(short *)(lVar17 + 6) != 0x1458 &&
                          (lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                          *(short *)(lVar17 + 6) != 0x1f3a)) &&
                         (lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                         *(short *)(lVar17 + 6) != 0x1eee)))) &&
                       (((lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                         *(short *)(lVar17 + 6) != 0x15c8 &&
                         (lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                         *(short *)(lVar17 + 6) != 0x15a8)) &&
                        (lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                        *(short *)(lVar17 + 6) != 0x15b2)))) &&
                      (((lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                        *(short *)(lVar17 + 6) != 0x15b6 &&
                        (lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                        *(short *)(lVar17 + 6) != 0x15ba)) &&
                       ((lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                        *(short *)(lVar17 + 6) != 0x24fe &&
                        ((((lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                           *(short *)(lVar17 + 6) != 0x15ce &&
                           (lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                           *(short *)(lVar17 + 6) != 0x15be)) &&
                          (lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                          *(short *)(lVar17 + 6) != 0x1bce)) &&
                         ((lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                          *(short *)(lVar17 + 6) != 0x1d5e &&
                          (lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                          *(short *)(lVar17 + 6) != 0x1d6a)))))))))))) &&
                    ((lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                     *(short *)(lVar17 + 6) != 0x1e4c &&
                     ((lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                      *(short *)(lVar17 + 6) != 0x1e52 &&
                      (lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                      *(short *)(lVar17 + 6) != 0x2360)))))) &&
                   ((((((lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                        *(short *)(lVar17 + 6) != 0x24d2 &&
                        (((lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                          *(short *)(lVar17 + 6) != 0x2490 &&
                          (lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                          *(short *)(lVar17 + 6) != 0x2c2e)) &&
                         (lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                         *(short *)(lVar17 + 6) != 0x2752)))) &&
                       (((lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                         *(short *)(lVar17 + 6) != 0x27fc &&
                         (lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                         *(short *)(lVar17 + 6) != 0x325a)) &&
                        (lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                        *(short *)(lVar17 + 6) != 0x2a8a)))) &&
                      ((lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                       *(short *)(lVar17 + 6) != 0x2808 &&
                       (lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                       *(short *)(lVar17 + 6) != 0x29e0)))) &&
                     ((lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                      *(short *)(lVar17 + 6) != 0x2c5c &&
                      (((lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                        *(short *)(lVar17 + 6) != 0x3748 &&
                        (lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                        *(short *)(lVar17 + 6) != 0x2aee)) &&
                       (lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                       *(short *)(lVar17 + 6) != 0x2908)))))) &&
                    (((lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                      *(short *)(lVar17 + 6) != 0x2db4 &&
                      (lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                      *(short *)(lVar17 + 6) != 0x2f0a)) &&
                     ((lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                      *(short *)(lVar17 + 6) != 0x2fec &&
                      (((lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                        *(short *)(lVar17 + 6) != 0x2fce &&
                        (lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                        *(short *)(lVar17 + 6) != 0x3340)) &&
                       ((lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                        *(short *)(lVar17 + 6) != 0x33ca &&
                        ((((lVar17 = FUN_1403b9d40(*(undefined8 *)(param_1 + 0x18),1),
                           *(short *)(lVar17 + 6) != 0x33cc && (plVar21 != (longlong *)0x0)) &&
                          (cVar9 = (**(code **)(*plVar21 + 0x3d0))
                                             (plVar21,*(undefined8 *)(param_1 + 0x18)),
                          cVar9 != '\0')) &&
                         ((cVar9 = FUN_1403dfa20(*(undefined8 *)(param_1 + 0x18),0), cVar9 == '\0'
                          && ((*(uint *)(*(longlong *)(param_1 + 0x18) + 0x250c) & 0x10000) == 0))))
                        )))))))))))) {
                  auVar43._4_4_ = uVar26;
                  auVar43._0_4_ = fVar32;
                  auVar43._8_4_ = uVar40;
                  auVar43._12_4_ = uVar41;
                  auVar44._4_12_ = auVar43._4_12_;
                  auVar44._0_4_ = fVar32 - 1.0;
                  uStack_260 = 0;
                  fStack_268 = (float)CONCAT31(fStack_268._1_3_,cVar8);
                  pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,param_5);
                  puStack_278 = (undefined8 *)
                                CONCAT44(puStack_278._4_4_,*(undefined4 *)(param_1 + 0x3c));
                  RenderPants(param_1,fVar36,auVar44._0_8_,psVar20[2]);
                }
                else {
                  cVar9 = FUN_140669660(psVar20[3]);
                  if ((cVar9 == '\0') || (psVar20[2] != 0x1896)) {
                    cVar9 = FUN_140669660(psVar20[3]);
                    if ((cVar9 != '\0') ||
                       ((plVar21 != (longlong *)0x0 &&
                        (cVar9 = (**(code **)(*plVar21 + 0x268))
                                           (plVar21,*(undefined8 *)(param_1 + 0x18)), cVar9 != '\0')
                        ))) {
                      auVar45._4_4_ = uVar26;
                      auVar45._0_4_ = fVar32;
                      auVar45._8_4_ = uVar40;
                      auVar45._12_4_ = uVar41;
                      auVar46._4_12_ = auVar45._4_12_;
                      auVar46._0_4_ = fVar32 - 1.0;
                      uStack_260 = 2;
                      fStack_268 = (float)CONCAT31(fStack_268._1_3_,cVar8);
                      pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,param_5);
                      puStack_278 = (undefined8 *)
                                    CONCAT44(puStack_278._4_4_,*(undefined4 *)(param_1 + 0x3c));
                      RenderPants(param_1,fVar36,auVar46._0_8_,psVar20[2]);
                    }
                    cVar9 = FUN_140668ae0(psVar20[3]);
                    if (cVar9 == '\0') {
                      fStack_258 = (float)((uint)fStack_258 & 0xffffff00);
                      uStack_260 = CONCAT31(uStack_260._1_3_,cVar8);
                      fStack_268 = *(float *)(param_1 + 0x3c);
                      pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,
                                                      *(undefined4 *)(param_1 + 0x38));
                      puStack_278 = (undefined8 *)CONCAT44(puStack_278._4_4_,fVar34);
                      RenderShoes(param_1,fVar36);
                    }
                    cVar9 = FUN_140669660(psVar20[3]);
                    if ((cVar9 != '\0') ||
                       ((plVar21 != (longlong *)0x0 &&
                        (cVar9 = (**(code **)(*plVar21 + 0x268))
                                           (plVar21,*(undefined8 *)(param_1 + 0x18)), cVar9 != '\0')
                        ))) {
                      auVar47._4_4_ = uVar26;
                      auVar47._0_4_ = fVar32;
                      auVar47._8_4_ = uVar40;
                      auVar47._12_4_ = uVar41;
                      auVar48._4_12_ = auVar47._4_12_;
                      auVar48._0_4_ = fVar32 - 1.0;
                      uStack_260 = 1;
                      fStack_268 = (float)CONCAT31(fStack_268._1_3_,cVar8);
                      pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,param_5);
                      puStack_278 = (undefined8 *)
                                    CONCAT44(puStack_278._4_4_,*(undefined4 *)(param_1 + 0x3c));
                      RenderPants(param_1,fVar36,auVar48._0_8_,psVar20[2]);
                    }
                    goto LAB_1404047fb;
                  }
                  if ((((*(char *)(*(longlong *)(param_1 + 0x18) + 0x2547) != '\0') ||
                       ((*(byte *)(*(longlong *)(param_1 + 0x18) + 0x250c) & 4) != 0)) ||
                      (uVar24 = FUN_1403bba20(), (uVar24 & 2) != 0)) ||
                     (cVar9 = FUN_1403fe450(param_1,0x20), cVar9 != '\0')) goto LAB_14040483e;
                  uVar16 = FUN_14044f930();
                  uStack_228 = (longlong *)0x0;
                  uVar26 = *(undefined4 *)(param_1 + 0x48);
                  fStack_220 = *(float *)(param_1 + 0x58);
                  fStack_21c = *(float *)(param_1 + 0x5c);
                  uStack_208 = (longlong *)CONCAT44(fStack_21c * 7.0 + fVar32,fVar36);
                  uVar23 = FUN_1403fe170(param_1);
                  uStack_230 = 2;
                  uStack_238 = 0;
                  uStack_240 = 0;
                  puStack_250 = &uStack_228;
                  fStack_258 = 0.0;
                  fStack_268 = (float)CONCAT31(fStack_268._1_3_,2);
                  pfStack_270 = &fStack_220;
                  puStack_278 = &uStack_208;
                  uStack_260 = uVar26;
                  cStack_248 = cVar8;
                  FUN_14044ff50(uVar16,uVar23,2,1);
                  fStack_258 = (float)((uint)fStack_258 & 0xffffff00);
                  uStack_260 = CONCAT31(uStack_260._1_3_,cVar8);
                  fStack_268 = *(float *)(param_1 + 0x3c);
                  pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,*(undefined4 *)(param_1 + 0x38))
                  ;
                  puStack_278 = (undefined8 *)CONCAT44(puStack_278._4_4_,fVar34);
                  RenderShoes(param_1,fVar36);
                  uVar16 = *(undefined8 *)(param_1 + 0xb0);
                  if (psVar20[2] == 0) {
                    iVar30 = *(int *)(*(longlong *)(param_1 + 0x18) + 0x25bc);
                    if (iVar30 == 2) {
                      uVar16 = *(undefined8 *)(param_1 + 400);
                    }
                    else {
                      plVar21 = plStack_200;
                      uVar15 = uStack_1e8;
                      if (iVar30 == 4) {
                        if (*(longlong *)(param_1 + 0x10) != 0) {
                          LOCK();
                          piVar1 = (int *)(*(longlong *)(param_1 + 0x10) + 8);
                          *piVar1 = *piVar1 + 1;
                          UNLOCK();
                        }
                        plVar21 = *(longlong **)(param_1 + 0x10);
                        uVar15 = 1;
                        if (*(longlong *)(*(longlong *)(param_1 + 8) + 0x128) == 0)
                        goto LAB_140404322;
                        bVar7 = true;
                      }
                      else {
LAB_140404322:
                        bVar7 = false;
                      }
                      if (((uVar15 & 1) != 0) && (plVar21 != (longlong *)0x0)) {
                        LOCK();
                        plVar22 = plVar21 + 1;
                        lVar17 = *plVar22;
                        *(int *)plVar22 = (int)*plVar22 + -1;
                        UNLOCK();
                        if ((int)lVar17 == 1) {
                          (**(code **)*plVar21)(plVar21);
                          LOCK();
                          piVar1 = (int *)((longlong)plVar21 + 0xc);
                          iVar30 = *piVar1;
                          *piVar1 = *piVar1 + -1;
                          UNLOCK();
                          if (iVar30 == 1) {
                            (**(code **)(*plVar21 + 8))(plVar21);
                          }
                        }
                      }
                      if (bVar7) {
                        if (*(longlong *)(param_1 + 0x10) != 0) {
                          LOCK();
                          piVar1 = (int *)(*(longlong *)(param_1 + 0x10) + 8);
                          *piVar1 = *piVar1 + 1;
                          UNLOCK();
                        }
                        plVar21 = *(longlong **)(param_1 + 0x10);
                        uVar16 = *(undefined8 *)(*(longlong *)(param_1 + 8) + 0x128);
                        if (plVar21 != (longlong *)0x0) {
                          LOCK();
                          plVar22 = plVar21 + 1;
                          lVar17 = *plVar22;
                          *(int *)plVar22 = (int)*plVar22 + -1;
                          UNLOCK();
                          if ((int)lVar17 == 1) {
                            (**(code **)*plVar21)(plVar21);
                            LOCK();
                            piVar1 = (int *)((longlong)plVar21 + 0xc);
                            iVar30 = *piVar1;
                            *piVar1 = *piVar1 + -1;
                            UNLOCK();
                            if (iVar30 == 1) {
                              (**(code **)(*plVar21 + 8))(plVar21);
                            }
                          }
                        }
                      }
                    }
                  }
                  uVar23 = FUN_14044f930();
                  uStack_228 = (longlong *)0x0;
                  fStack_220 = *(float *)(param_1 + 0x58);
                  fStack_21c = *(float *)(param_1 + 0x5c);
                  uStack_208 = (longlong *)CONCAT44(fVar32 - fStack_21c,fVar36);
                  uStack_230 = 2;
                  uStack_238 = 0;
                  uStack_240 = 0;
                  puStack_250 = &uStack_228;
                  fStack_258 = 0.0;
                  uStack_260 = *(uint *)(param_1 + 0x48);
                  fStack_268 = (float)CONCAT31(fStack_268._1_3_,2);
                  pfStack_270 = &fStack_220;
                  puStack_278 = &uStack_208;
                  cStack_248 = cVar8;
                  FUN_14044ff50(uVar23,uVar16,1,0);
                }
              }
            }
            else {
              cVar9 = FUN_140668ae0(psVar20[3]);
              if (cVar9 == '\0') {
                fStack_258 = (float)((uint)fStack_258 & 0xffffff00);
                uStack_260 = CONCAT31(uStack_260._1_3_,cVar8);
                fStack_268 = *(float *)(param_1 + 0x3c);
                pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,*(undefined4 *)(param_1 + 0x38));
                puStack_278 = (undefined8 *)CONCAT44(puStack_278._4_4_,fVar34);
                RenderShoes(param_1,fVar36);
              }
              if ((plVar21 == (longlong *)0x0) ||
                 (cVar9 = (**(code **)(*plVar21 + 0x2a8))(plVar21,*(undefined8 *)(param_1 + 0x18)),
                 cVar9 != '\0')) {
                uStack_260 = 0;
                fStack_268 = (float)CONCAT31(fStack_268._1_3_,cVar8);
                pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,param_5);
                puStack_278 = (undefined8 *)
                              CONCAT44(puStack_278._4_4_,*(undefined4 *)(param_1 + 0x3c));
                RenderPants(param_1,fVar36);
              }
LAB_1404047fb:
              cVar9 = FUN_140668ae0(psVar20[3]);
              if (cVar9 != '\0') {
                fStack_258 = (float)((uint)fStack_258 & 0xffffff00);
                uStack_260 = CONCAT31(uStack_260._1_3_,cVar8);
                fStack_268 = *(float *)(param_1 + 0x3c);
                pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,*(undefined4 *)(param_1 + 0x38));
                puStack_278 = (undefined8 *)CONCAT44(puStack_278._4_4_,fVar34);
                RenderShoes(param_1,fVar36);
              }
            }
LAB_14040483e:
            plVar21 = plStack_200;
            if ((plStack_200 == (longlong *)0x0) ||
               ((*(ushort *)((longlong)plStack_200 + 0x72) & 0x2000) == 0)) {
              uStack_260 = uStack_260 & 0xffffff00;
              fStack_268 = (float)((uint)fStack_268 & 0xffffff00);
              pfStack_270 = (float *)CONCAT71(pfStack_270._1_7_,cVar8);
              puStack_278 = (undefined8 *)
                            CONCAT44(puStack_278._4_4_,*(undefined4 *)(param_1 + 0x3c));
              RenderChestItem(param_1,fVar36);
            }
            iVar30 = 0;
            uVar16 = FUN_140661970();
            sVar14 = psVar20[7];
            lVar17 = FUN_140095940(uVar16,sVar14);
            if ((*(int *)(lVar17 + 0x58) == 0xf) || (*(int *)(lVar17 + 0x58) - 0x10U < 2)) {
              iVar30 = 1;
            }
            cVar9 = FUN_1403fe7a0(param_1,sVar14);
            iVar28 = 0;
            if (cVar9 == '\0') {
              iVar28 = iVar30;
            }
            cVar9 = FUN_1403fe7a0(param_1,psVar20[4]);
            if (cVar9 != '\0') {
              iVar28 = 2;
            }
            uVar16 = FUN_140661970();
            lVar17 = FUN_140095940(uVar16,psVar20[4]);
            if (*(int *)(lVar17 + 0x58) == 0xd) {
              iVar28 = -1;
            }
            else if (iVar28 == 0) {
              pfStack_270 = (float *)CONCAT71(pfStack_270._1_7_,cVar8);
              puStack_278 = (undefined8 *)
                            CONCAT44(puStack_278._4_4_,*(undefined4 *)(param_1 + 0x3c));
              FUN_1404102a0(param_1,fVar36);
            }
            pfStack_270._0_1_ = cVar8;
            puStack_278._0_4_ = (float)*(undefined4 *)(param_1 + 0x3c);
            FUN_140416060(param_1,fVar36);
            if (iVar28 == 1) {
              puStack_278._0_4_ = *(float *)(param_1 + 0x3c);
              pfStack_270._0_1_ = cVar8;
              FUN_1404102a0(param_1,fVar36);
            }
            if ((psVar20[5] == 0x28fe) &&
               (uVar15 = FUN_1403bba20(lStack_1f0), (uVar15 >> 8 & 1) == 0)) {
              puStack_278._0_4_ = *(float *)(param_1 + 0x3c);
              pfStack_270._0_1_ = cVar8;
              FUN_140416950(param_1,fVar36);
            }
            pfStack_270 = (float *)CONCAT71(pfStack_270._1_7_,cVar8);
            puStack_278 = (undefined8 *)CONCAT44(puStack_278._4_4_,*(undefined4 *)(param_1 + 0x3c));
            FUN_140416950(param_1,fVar36);
            if (iVar28 == 2) {
              pfStack_270 = (float *)CONCAT71(pfStack_270._1_7_,cVar8);
              puStack_278 = (undefined8 *)
                            CONCAT44(puStack_278._4_4_,*(undefined4 *)(param_1 + 0x3c));
              FUN_1404102a0(param_1,fVar36);
            }
            if ((plVar21 != (longlong *)0x0) &&
               ((*(ushort *)((longlong)plVar21 + 0x72) & 0x2000) != 0)) {
              uStack_260 = uStack_260 & 0xffffff00;
              fStack_268 = (float)((uint)fStack_268 & 0xffffff00);
              pfStack_270 = (float *)CONCAT71(pfStack_270._1_7_,cVar8);
              puStack_278 = (undefined8 *)
                            CONCAT44(puStack_278._4_4_,*(undefined4 *)(param_1 + 0x3c));
              RenderChestItem(param_1,fVar36);
            }
            puStack_278 = (undefined8 *)CONCAT71(puStack_278._1_7_,cVar8);
            FUN_140407fb0(param_1,fVar36);
            plVar21 = uStack_210;
            if ((uStack_210 == (longlong *)0x0) || ((int)uStack_210[0xb] != 8)) {
              bVar7 = false;
            }
            else {
              bVar7 = true;
            }
            if ((((*(uint *)(*(longlong *)(param_1 + 0x18) + 0x250c) & 0x10000) != 0) ||
                (uStack_210 == (longlong *)0x0)) || (!bVar7)) {
              fStack_258 = param_5;
              uStack_260 = CONCAT31(uStack_260._1_3_,cVar8);
              fStack_268 = *(float *)(param_1 + 0x3c);
              pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,*(undefined4 *)(param_1 + 0x38));
              puStack_278 = (undefined8 *)CONCAT44(puStack_278._4_4_,(uint)(ushort)psVar20[5]);
              RenderFrontArm(param_1,fVar36);
            }
            uVar3 = *(undefined1 *)(*(longlong *)(param_1 + 0x18) + 0x250e);
            puStack_278._0_1_ = 1;
            uVar11 = FUN_1403fa0d0(*(longlong *)(param_1 + 0x18),1,1);
            uVar10 = FUN_1403fa110(plVar21);
            uVar12 = FUN_1403fa090(*(undefined8 *)(param_1 + 0x18));
            uVar13 = FUN_1403fa060(*(undefined8 *)(param_1 + 0x18));
            uStack_260 = CONCAT31(uStack_260._1_3_,uVar3) & 0xffffff01;
            fStack_268 = (float)CONCAT31(fStack_268._1_3_,uVar11);
            pfStack_270 = (float *)CONCAT71(pfStack_270._1_7_,uVar10);
            puStack_278 = (undefined8 *)CONCAT71(puStack_278._1_7_,uStack_210 != (longlong *)0x0);
            cVar9 = FUN_1403fd650(param_1,*(char *)(*(longlong *)(param_1 + 0x18) + 0x2620) ==
                                          '\x1e',uVar13,uVar12);
            if (cVar9 != '\0') {
              uStack_260 = CONCAT31(uStack_260._1_3_,cVar8);
              fStack_268 = *(float *)(*(longlong *)(param_1 + 0x18) + 0x26a0);
              pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,(uint)(ushort)psVar20[5]);
              puStack_278 = (undefined8 *)
                            CONCAT44(puStack_278._4_4_,*(undefined4 *)(param_1 + 0x3c));
              RenderBackArm(param_1,fVar36);
            }
            if (((psVar20[3] == 0x3f4) || (cVar9 = FUN_140667c70(psVar20[3]), cVar9 != '\0')) ||
               (cVar9 = FUN_140667cf0(psVar20[3]), cVar9 != '\0')) {
              fStack_258 = (float)((uint)fStack_258 & 0xffffff00);
              uStack_260 = CONCAT31(uStack_260._1_3_,cVar8);
              fStack_268 = *(float *)(param_1 + 0x3c);
              pfStack_270 = (float *)CONCAT44(pfStack_270._4_4_,*(undefined4 *)(param_1 + 0x38));
              puStack_278 = (undefined8 *)CONCAT44(puStack_278._4_4_,fVar34);
              FUN_14041c580(param_1,fVar36);
            }
            lVar17 = lStack_1f0;
            if ((param_5 == 0.0) &&
               ((((sVar14 = psVar20[6], sVar14 == 0xc3e || (sVar14 == 0x1774)) ||
                 ((sVar14 == 0x1c88 || (sVar14 == 0x1ee6)))) &&
                (((*(uint *)(*(longlong *)(param_1 + 0x18) + 0x250c) & 0x10000) == 0 &&
                 (*(char *)(lStack_1f0 + 0x2547) == '\0')))))) {
              uVar16 = FUN_14044dbd0();
              plStack_200 = (longlong *)FUN_14044da70(uVar16,psVar20[6],0);
              if (plStack_200 != (longlong *)0x0) {
                uVar26 = 1;
                *(undefined4 *)((longlong)plStack_200 + 0x34) = 1;
                fVar32 = (float)FUN_141211400();
                fVar31 = *(float *)(param_1 + 0x58);
                fVar33 = (float)FUN_141211400();
                fVar34 = (param_4 - 34.0) * *(float *)(param_1 + 0x5c) + fVar33;
                sVar14 = psVar20[6];
                if (sVar14 == 0x1774) {
                  uStack_1f8 = 0;
                  uVar26 = 6;
                  fVar34 = (param_4 - 31.0) * *(float *)(param_1 + 0x5c) + fVar33;
                }
                else if (sVar14 == 0x1c88) {
                  uStack_1f8 = 4;
                  uVar26 = 2;
                }
                else if (sVar14 == 0x1ee6) {
                  uStack_1f8 = 0x19;
                  uVar26 = 3;
                }
                fVar35 = (float)FUN_140d0fa30(3000);
                fVar37 = (float)FUN_140d0fa30(0x9c4);
                fVar42 = ABS(*(float *)(lVar17 + 0x2524) / 2000.0);
                fVar33 = 0.5;
                if (fVar42 <= 0.5) {
                  fVar33 = fVar42;
                }
                uVar16 = FUN_14044f930();
                cVar8 = *(char *)(lVar17 + 0x254e);
                uStack_228 = (longlong *)0x0;
                fVar42 = (float)FUN_140d0fa30(4000);
                fVar38 = (float)FUN_140d0fa30(5000);
                fVar39 = (float)FUN_140d0fa30(7000);
                plVar21 = plStack_200;
                uStack_260 = ((0xeb - (int)(fVar38 * -20.0)) * 0x100 - (int)(fVar39 * -20.0)) *
                             0x10000 + (0xebff8c - (int)(fVar42 * -30.0));
                fStack_220 = ((fVar35 * 0.05 + 1.3) - fVar33) * *(float *)(param_1 + 0x58);
                fStack_21c = (fVar37 * 0.05 + 1.3 + fVar33) * *(float *)(param_1 + 0x5c);
                uStack_210 = (longlong *)CONCAT44(fVar34,fVar32 + param_3 * fVar31);
                uStack_230 = 2;
                uStack_238 = 0;
                uStack_240 = 0;
                puStack_250 = &uStack_228;
                fStack_258 = 0.0;
                fStack_268 = (float)CONCAT31(fStack_268._1_3_,1);
                pfStack_270 = &fStack_220;
                puStack_278 = &uStack_210;
                cStack_248 = cVar8;
                FUN_14044ff50(uVar16,plStack_200,uStack_1f8,uVar26);
                *(undefined4 *)((longlong)plVar21 + 0x34) = 2;
                lVar17 = lStack_1f0;
              }
            }
            fVar31 = 3.0;
            if ((psVar20[3] == 0x137e) &&
               (*(char *)(*(longlong *)(param_1 + 0x18) + 0x2620) == '\x03')) {
              uVar16 = FUN_14044dbd0();
              uVar16 = FUN_14044da70(uVar16,0x137e,1);
              puStack_278 = (undefined8 *)CONCAT44(puStack_278._4_4_,0x40800000);
              FUN_1403dea10(*(undefined8 *)(param_1 + 0x18),&plStack_200,param_1 + 0x58,0x40c00000);
              fVar32 = (float)(int)((uint)*(byte *)(lVar17 + 0x254e) * -2 + 1) *
                       *(float *)(*(longlong *)(param_1 + 0x18) + 0x26a4);
              lVar19 = *(longlong *)(*(longlong *)(param_1 + 0x18) + 0x2f00);
              if ((lVar19 != 0) && (1 < *(int *)(lVar19 + 0xd0))) {
                if (*(byte *)(lVar17 + 0x254e) == 0) {
                  lVar19 = FUN_140394930();
                  fVar33 = (float)(*(uint *)(lVar19 + 0x2fc) % 0x2d0) * 0.5;
                }
                else {
                  lVar19 = FUN_140394930();
                  fVar33 = 360.0 - (float)(*(uint *)(lVar19 + 0x2fc) % 0x2d0) * 0.5;
                }
                fVar32 = fVar32 + fVar33;
              }
              uVar23 = FUN_14044f930();
              uStack_228 = (longlong *)0x3f0000003f000000;
              fStack_220 = *(float *)(param_1 + 0x58);
              fStack_21c = *(float *)(param_1 + 0x5c);
              uStack_210 = plStack_200;
              uStack_230 = 2;
              uStack_238 = 0;
              uStack_240 = 0;
              cStack_248 = *(char *)(lVar17 + 0x254e);
              puStack_250 = &uStack_228;
              uStack_260 = *(uint *)(param_1 + 0x3c);
              fStack_268 = (float)CONCAT31(fStack_268._1_3_,1);
              pfStack_270 = &fStack_220;
              puStack_278 = &uStack_210;
              fStack_258 = fVar32;
              FUN_14044ff50(uVar23,uVar16,6,4);
            }
            lVar17 = *(longlong *)(param_1 + 0x18);
            uVar15 = *(uint *)(lVar17 + 0x250c);
            puVar6 = *(undefined8 **)(lVar17 + 0x2f38);
            for (puVar29 = *(undefined8 **)(lVar17 + 0x2f30); puVar29 != puVar6;
                puVar29 = puVar29 + 1) {
              plVar21 = (longlong *)*puVar29;
              cVar8 = (**(code **)(*plVar21 + 0x410))(plVar21,*(undefined8 *)(param_1 + 0x18));
              if ((cVar8 != '\0') &&
                 ((cVar8 = (**(code **)(*plVar21 + 0x208))(plVar21), cVar8 != '\0' ||
                  ((uVar15 & 0x10000) == 0)))) {
                (**(code **)(*plVar21 + 0x108))(plVar21,fVar36);
              }
            }
            if ((*(uint *)(*(longlong *)(param_1 + 0x18) + 0x2510) & 0x1000) != 0) {
              uVar16 = FUN_140661970();
              lVar17 = FUN_140661440(uVar16,0xe20);
              if (lVar17 != 0) {
                uVar16 = FUN_14044dbd0();
                lVar19 = FUN_14044da70(uVar16,0xe20,0);
                if (lVar19 != 0) {
                  cVar8 = *(char *)(*(longlong *)(*(longlong *)(param_1 + 0x18) + 0x2f00) + 0x61);
                  if (cVar8 != '\0') {
                    fVar31 = -3.0;
                  }
                  lVar25 = FUN_1403949d0();
                  uVar15 = *(uint *)(lVar25 + 0x2fc);
                  fVar36 = (float)FUN_140d0f9c0(1000);
                  uVar16 = FUN_14044f930();
                  uStack_228 = (longlong *)0x0;
                  fStack_220 = fVar36 * 0.2 + 0.4;
                  uStack_210 = (longlong *)
                               CONCAT44(*(float *)(*(longlong *)(param_1 + 0x18) + 0x251c) - 13.0,
                                        fVar31 + *(float *)(*(longlong *)(param_1 + 0x18) + 0x2518))
                  ;
                  uStack_230 = 2;
                  uStack_238 = 0;
                  uStack_240 = 0;
                  puStack_250 = &uStack_228;
                  fStack_258 = 0.0;
                  uStack_260 = 0xffffff96;
                  fStack_268 = (float)CONCAT31(fStack_268._1_3_,1);
                  pfStack_270 = &fStack_220;
                  puStack_278 = &uStack_210;
                  cStack_248 = cVar8;
                  fStack_21c = fStack_220;
                  FUN_14044ff50(uVar16,lVar19,*(byte *)(lVar17 + 0x60) + 1 + (uVar15 / 200 & 1),
                                *(undefined1 *)(lVar17 + 0x61));
                }
              }
            }
            if ((*(uint *)(*(longlong *)(param_1 + 0x18) + 0x2510) & 0x4000) != 0) {
              FUN_140410ab0(param_1);
            }
            FUN_140427930();
            lVar17 = lStack_1f0;
            lVar19 = FUN_1403b9d40(lStack_1f0,1);
            if ((((*(short *)(lVar19 + 4) == 0x2aa2) ||
                 (lVar17 = FUN_1403b9d40(lVar17,1), *(short *)(lVar17 + 2) == 0x384e)) &&
                (cVar8 = FUN_1403fe360(param_1), cVar8 == '\0')) &&
               (*(char *)(*(longlong *)(param_1 + 0x18) + 0x30e8) == '\x01')) {
              lVar17 = FUN_14044f930();
              *(undefined1 *)(lVar17 + 0x5c) = 1;
            }
            goto LAB_140405314;
          }
          puStack_278 = (undefined8 *)
                        CONCAT44(puStack_278._4_4_,
                                 *(undefined4 *)(*(longlong *)(param_1 + 0x18) + 0x2540));
          RenderSitting(param_1,param_3);
        }
      }
    }
    else {
      FUN_14040f120(param_1,param_3);
    }
LAB_1404052cb:
    uVar16 = FUN_140d56720(&uStack_180);
    FUN_1404d3080(uVar16);
    if (param_7 == '\0') goto LAB_14040534d;
    uVar16 = FUN_140394930();
    cVar8 = FUN_140394fc0(uVar16,0x100);
  }
  else {
    FUN_14040f4d0(param_1,param_3);
LAB_140405314:
    uVar16 = FUN_140d56720(&uStack_180);
    FUN_1404d3080(uVar16);
    if (param_7 == '\0') goto LAB_14040534d;
    uVar16 = FUN_140394930();
    cVar8 = FUN_140394fc0(uVar16,0x100);
  }
  if (cVar8 == '\0') {
    FUN_14040d370(param_1);
  }
LAB_14040534d:
  lVar17 = FUN_14044f930();
  *(undefined1 *)(lVar17 + 0x5c) = 1;
  return;
}

