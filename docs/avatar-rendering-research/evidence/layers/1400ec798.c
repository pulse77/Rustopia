
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Type propagation algorithm not settling */

void FUN_1400ec798(longlong param_1,undefined8 param_2,float param_3,float param_4,uint param_5,
                  uint param_6,float param_7,byte param_8,float param_9)

{
  undefined1 uVar1;
  byte bVar2;
  uint uVar3;
  longlong *plVar4;
  bool bVar5;
  float fVar6;
  undefined4 *puVar7;
  char cVar8;
  ushort uVar9;
  int iVar10;
  undefined4 uVar11;
  int iVar12;
  undefined8 uVar13;
  undefined8 uVar14;
  ulonglong uVar15;
  float *pfVar16;
  longlong lVar17;
  ulonglong uVar18;
  longlong *plVar19;
  ulonglong uVar20;
  byte bVar21;
  longlong lVar22;
  undefined8 in_R8;
  ulonglong uVar23;
  uint uVar24;
  undefined1 uVar25;
  float fVar26;
  float fVar27;
  float fVar28;
  float fVar29;
  float fVar30;
  float fVar31;
  float fVar32;
  float fVar33;
  undefined1 in_XMM1 [16];
  float fVar34;
  float fVar35;
  undefined1 auStack_298 [32];
  undefined8 local_278;
  float *local_270;
  undefined8 *local_268;
  undefined8 *local_260;
  float local_258;
  float *local_250;
  uint local_248;
  undefined1 local_240;
  byte local_238;
  float local_234;
  float local_230;
  float local_22c;
  float local_228;
  byte local_224;
  undefined8 local_220;
  char local_210;
  float local_208;
  float local_204;
  float local_1f8;
  float local_1f4;
  undefined8 local_1e8;
  float local_1d8;
  float local_1d4;
  undefined8 local_1d0;
  undefined8 local_1c0;
  float local_1b8;
  float local_1b4;
  undefined8 local_1b0;
  undefined8 uStack_1a8;
  undefined8 local_1a0;
  undefined8 local_198;
  undefined4 local_190;
  longlong local_188;
  uint local_180;
  float local_178;
  float fStack_174;
  ulonglong local_170;
  longlong lStack_168;
  longlong local_160;
  undefined4 *local_158;
  longlong lStack_150;
  longlong local_148;
  undefined8 local_140;
  undefined8 local_138 [2];
  undefined8 local_128;
  ulonglong local_120;
  undefined1 local_118;
  undefined7 uStack_117;
  undefined8 local_108;
  ulonglong local_100;
  ulonglong local_f8;
  
  local_140 = 0xfffffffffffffffe;
  local_f8 = DAT_1403fff60 ^ (ulonglong)auStack_298;
  local_238 = param_8;
  local_190 = 5;
  local_278 = (float *)CONCAT71(local_278._1_7_,param_8);
  local_228 = in_XMM1._0_4_;
  local_1d8 = param_4;
  FUN_1400aa7f4(&local_1b8,param_2,in_R8,(float *)(param_1 + 0x48));
  lVar17 = *(longlong *)(param_1 + 8);
  if (*(char *)(lVar17 + 0x125e) != '\0') {
    return;
  }
  uVar25 = 1;
  bVar5 = true;
  if ((*(uint *)(lVar17 + 0x1224) >> 3 & 1) != 0) {
    return;
  }
  cVar8 = FUN_1400b9544();
  if (cVar8 != '\0') {
    return;
  }
  local_210 = '\x01';
  lVar22 = *(longlong *)(param_1 + 8);
  local_224 = *(byte *)(lVar22 + 0x1226) & 1;
  if (local_224 != 0) {
    lVar17 = 0x1cee;
    if (*(short *)(lVar22 + 0x1a) != 0x1cee) {
      lVar17 = 0x20f0;
      uVar9 = *(short *)(lVar22 + 0x1a) + 0xdf10;
      if ((6 < uVar9) || (lVar17 = 0, (0x55U >> (uVar9 & 0x1f) & 1) == 0)) goto LAB_1400ec8e0;
    }
    local_210 = '\0';
  }
LAB_1400ec8e0:
  uVar20 = (ulonglong)param_5;
  if (param_5 == 0xce4) {
    uVar20 = 0;
  }
  local_178 = *(float *)(param_1 + 0x48);
  fStack_174 = *(float *)(param_1 + 0x4c);
  cVar8 = *(char *)(lVar22 + 0x1294);
  uVar18 = CONCAT71((int7)((ulonglong)lVar17 >> 8),cVar8);
  uVar23 = 0xb4a;
  iVar12 = (int)uVar20;
  if ((((((cVar8 == '\x0f') && (*(char *)(lVar22 + 0x130d) == '\0')) && (iVar12 != 0x622)) &&
       ((iVar12 != 0x6ae && (iVar12 != 0x6b0)))) && (iVar12 != 0xb4a)) &&
     (((iVar12 != 0x18a4 && (iVar12 != 0x10b6)) &&
      ((iVar12 != 0x1224 && (((iVar12 != 0x179c && (iVar12 != 0x1c4e)) && (iVar12 != 0x1f3c))))))))
  {
    local_178 = local_178 * 1.8;
    fStack_174 = fStack_174 * 1.8;
  }
  fVar6 = fStack_174;
  fVar33 = local_178;
  if (cVar8 == '\x12') {
    param_3 = param_3 - *(float *)(lVar22 + 0x12b0) * 4.0;
  }
  local_234 = param_7;
  if ((*(int *)(lVar22 + 0x15e4) != 0) && (0xe0 < SUB41(param_7,0))) {
    local_234 = *(float *)(lVar22 + 0x15ec);
  }
  if (cVar8 == '\x18') {
    fVar35 = *(float *)(lVar22 + 0x12b0);
    uVar18 = (ulonglong)((uint)param_8 * 2);
    in_XMM1._0_4_ = in_XMM1._0_4_ + (float)(int)((uint)param_8 * -2 + 1) * (fVar35 + fVar35);
    param_3 = param_3 + fVar35;
    local_228 = in_XMM1._0_4_;
  }
  uVar18 = uVar18 & 0xffffffffffffff00;
  local_230 = (float)uVar18;
  local_180 = 3;
  fVar35 = in_XMM1._0_4_;
  if ((*(byte *)(lVar22 + 0x1226) & 1) == 0) {
    plVar19 = *(longlong **)(lVar22 + 0x1600);
    local_1e8 = 0;
    uVar15 = (ulonglong)((longlong)*(longlong **)(lVar22 + 0x1608) + (7 - (longlong)plVar19)) >> 3;
    if (*(longlong **)(lVar22 + 0x1608) < plVar19) {
      uVar15 = 0;
    }
    if (uVar15 != 0) {
      do {
        plVar4 = (longlong *)*plVar19;
        if ((*(int *)((longlong)plVar4 + 0x1c) == iVar12) && (iVar12 != 0)) {
          DAT_14040a8ac = DAT_14040a8ac + 0x19;
          plVar4[2] = *(longlong *)(param_1 + 8);
          cVar8 = (**(code **)(*plVar4 + 0x130))(plVar4);
          if (cVar8 != '\0') {
            local_258 = param_9;
            local_260 = (undefined8 *)CONCAT71(local_260._1_7_,param_8);
            local_268 = (undefined8 *)CONCAT44(local_268._4_4_,local_234);
            local_270 = (float *)CONCAT44(local_270._4_4_,param_6);
            local_278 = (float *)CONCAT44(local_278._4_4_,iVar12);
            (**(code **)(*plVar4 + 0xd0))(plVar4);
            if (DAT_14040a8b0 < 82.9637) {
              DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
            }
          }
          cVar8 = (**(code **)(*plVar4 + 0x138))(plVar4,5);
          local_230 = (float)((uint)local_230 & 0xff);
          if (cVar8 != '\0') {
            local_230 = 1.4013e-45;
          }
          uVar18 = (ulonglong)(uint)local_230;
        }
        plVar19 = plVar19 + 1;
        local_1e8 = local_1e8 + 1;
      } while (local_1e8 != uVar15);
      if ((char)uVar18 != '\0') goto LAB_1400ef155;
    }
  }
  if ((((iVar12 == 0x622) || (iVar12 == 0x6ae)) || (iVar12 == 0x6b0)) ||
     ((iVar12 == 0x179c || (iVar12 == 0x1c4e)))) {
    uVar13 = FUN_1400a6ea0();
    uVar13 = FUN_1402a5bcc(uVar13,uVar20 & 0xffff,0);
    DAT_14040a8b0 = DAT_14040a8b0 + 0.0;
    lVar17 = FUN_1400a20d8();
    lVar22 = (longlong)iVar12 * 0x378 + *(longlong *)(lVar17 + 8);
    lVar17 = *(longlong *)(param_1 + 8);
    if ((*(char *)(lVar17 + 0x130d) != '\0') && (*(char *)(lVar17 + 0x1294) != '\f')) {
      *(undefined4 *)(lVar17 + 0x12c8) = 0x43a50000;
    }
    lVar17 = *(longlong *)(param_1 + 8);
    fVar34 = *(float *)(lVar17 + 0x1304);
    fVar26 = *(float *)(lVar17 + 0x1308);
    cVar8 = FUN_1400d5f0c(lVar17,1);
    if (cVar8 != '\0') {
      DAT_14040a8ac = DAT_14040a8ac + 1;
      fVar34 = *(float *)(param_1 + 0x48);
      fVar34 = (fVar35 - fVar34 * 7.0) + fVar34 * 14.0 * (float)param_8;
      fVar26 = *(float *)(param_1 + 0x4c);
      if (iVar12 == 0x1c4e) {
        param_4 = 260.0;
        fVar26 = fVar26 + fVar26;
      }
      else {
        param_4 = 330.0;
        fVar26 = fVar26 * 12.0;
      }
      fVar26 = param_3 - fVar26;
    }
    fVar27 = (float)FUN_1402cfcd0();
    fVar35 = *(float *)(param_1 + 0x48);
    fVar28 = (float)FUN_1402d0260();
    local_220 = (undefined8 *)0x0;
    local_1d0 = CONCAT44(fVar6,fVar33);
    local_1e8 = CONCAT44(fVar26 + *(float *)(param_1 + 0x4c) * 6.0 * fVar28,
                         fVar34 + fVar35 * 6.0 * fVar27);
    bVar21 = *(byte *)(lVar22 + 0x61);
    uVar1 = *(undefined1 *)(lVar22 + 0x60);
    uVar14 = FUN_1401b4b80();
    local_240 = 0;
    local_248 = CONCAT31(local_248._1_3_,param_8);
    local_250 = (float *)&local_220;
    local_260 = (undefined8 *)CONCAT44(local_260._4_4_,local_234);
    local_268 = (undefined8 *)CONCAT44(local_268._4_4_,5);
    local_270 = (float *)&local_1d0;
    local_278 = (float *)&local_1e8;
    uVar23 = (ulonglong)bVar21;
    local_258 = (float)(int)(1 - ((uint)param_8 + (uint)param_8)) * param_4;
    FUN_1402a70d8(uVar14,uVar13,uVar1,uVar23);
    uVar20 = 0;
    param_4 = local_1d8;
    fVar35 = local_228;
  }
  if ((int)uVar20 == 0x1f3c) {
    uVar13 = FUN_1400a6ea0();
    uVar13 = FUN_1402a5bcc(uVar13,0x1f3c,0);
    lVar17 = FUN_1400a20d8();
    lVar17 = *(longlong *)(lVar17 + 8);
    lVar22 = *(longlong *)(param_1 + 8);
    uVar20 = 0;
    if ((*(char *)(lVar22 + 0x130d) != '\0') && (*(char *)(lVar22 + 0x1294) != '\f')) {
      *(undefined4 *)(lVar22 + 0x12c8) = 0x43a50000;
    }
    if (param_8 == 0) {
      if (DAT_14040a8b0 < 101.044) {
        DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
      }
      DAT_14040a8b0 = DAT_14040a8b0 + 229747.0;
      local_220 = (undefined8 *)0x0;
      local_1d0 = CONCAT44(fVar6,fVar33);
      local_1e8 = CONCAT44(param_3 - 20.0,fVar35 - 3.0);
      bVar21 = *(byte *)(lVar17 + 0x6c5881);
      uVar1 = *(undefined1 *)(lVar17 + 0x6c5880);
      uVar14 = FUN_1401b4b80();
      local_248 = local_248 & 0xffffff00;
    }
    else {
      local_220 = (undefined8 *)0x0;
      local_1d0 = CONCAT44(fVar6,fVar33);
      local_1e8 = CONCAT44(param_3 - 20.0,fVar35 + 3.0);
      bVar21 = *(byte *)(lVar17 + 0x6c5881);
      uVar1 = *(undefined1 *)(lVar17 + 0x6c5880);
      uVar14 = FUN_1401b4b80();
      local_248 = CONCAT31(local_248._1_3_,param_8);
    }
    local_240 = 0;
    local_250 = (float *)&local_220;
    local_258 = 0.0;
    local_260 = (undefined8 *)CONCAT44(local_260._4_4_,local_234);
    local_268 = (undefined8 *)CONCAT44(local_268._4_4_,5);
    local_270 = (float *)&local_1d0;
    local_278 = (float *)&local_1e8;
    uVar23 = (ulonglong)bVar21;
    FUN_1402a70d8(uVar14,uVar13,uVar1,uVar23);
    DAT_14040a8b0 = DAT_14040a8b0 + 133070.0;
  }
  uVar24 = 0;
  iVar12 = (int)uVar20;
  fVar34 = local_234;
  fVar35 = local_228;
  if (iVar12 == 0xb4a) {
    if (*(char *)(*(longlong *)(param_1 + 8) + 0x1294) != '\x04') {
      uVar13 = FUN_1400a6ea0();
      uVar13 = FUN_1402a5bcc(uVar13,0xb4a,0);
      lVar17 = FUN_1400a20d8();
      lVar17 = *(longlong *)(lVar17 + 8);
      DAT_14040a8ac = DAT_14040a8ac + 6;
      lVar22 = *(longlong *)(param_1 + 8);
      fVar35 = *(float *)(lVar22 + 0x1304);
      fVar34 = *(float *)(lVar22 + 0x1308);
      uVar20 = 0;
      if (*(char *)(lVar22 + 0x130d) != '\0') {
        *(undefined4 *)(lVar22 + 0x12c8) = 0x43700000;
      }
      fVar26 = local_1d8 * (float)(int)(1 - ((uint)param_8 + (uint)param_8));
      if ((*(char *)(*(longlong *)(param_1 + 8) + 0x130d) == '\0') &&
         (*(byte *)(*(longlong *)(param_1 + 8) + 0x1294) < 2)) {
        fVar35 = (local_228 + 6.0) - (float)(((uint)param_8 + (uint)param_8 * 2) * 4);
        DAT_14040a8b0 = DAT_14040a8b0 + 1.0;
        FUN_14009045c(400);
        fVar34 = (float)FUN_1400904ec();
        fVar34 = fVar34 * 8.0 + (param_3 - 12.0);
        lVar22 = FUN_1400a2050();
        fVar26 = (float)((ulonglong)(uint)(*(int *)(lVar22 + 0x2ec) * 0x168) / 2000);
      }
      else {
        fVar27 = (float)FUN_1402cfcd0();
        fVar35 = fVar35 + fVar27 * 8.0 * *(float *)(param_1 + 0x48);
        fVar27 = (float)FUN_1402d0260();
        fVar34 = fVar34 + (fVar27 * 8.0 * *(float *)(param_1 + 0x4c) -
                          *(float *)(param_1 + 0x4c) * 3.0);
      }
      local_220 = (undefined8 *)0x0;
      local_1d0 = CONCAT44(fVar6,fVar33);
      local_1e8 = CONCAT44(fVar34,fVar35);
      bVar21 = *(byte *)(lVar17 + 0x272911);
      uVar1 = *(undefined1 *)(lVar17 + 0x272910);
      uVar14 = FUN_1401b4b80();
      local_240 = 0;
      local_248 = local_248 & 0xffffff00;
      local_250 = (float *)&local_220;
      local_260 = (undefined8 *)CONCAT44(local_260._4_4_,local_234);
      local_268 = (undefined8 *)CONCAT44(local_268._4_4_,1);
      local_270 = (float *)&local_1d0;
      local_278 = (float *)&local_1e8;
      uVar23 = (ulonglong)bVar21;
      local_258 = fVar26;
      FUN_1402a70d8(uVar14,uVar13,uVar1,uVar23);
      fVar34 = local_234;
      fVar35 = local_228;
    }
  }
  else if (iVar12 == 0x18a4) {
    if (*(char *)(*(longlong *)(param_1 + 8) + 0x1294) != '\x04') {
      uVar13 = FUN_1400a6ea0();
      uVar23 = FUN_1402a5bcc(uVar13,0x18a4,0);
      lVar17 = FUN_1400a20d8();
      fVar35 = local_228;
      fVar34 = local_234;
      lVar17 = *(longlong *)(lVar17 + 8);
      if (*(char *)(*(longlong *)(param_1 + 8) + 0x130d) != '\0') {
        *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x12c8) = 0x43700000;
      }
      local_220 = (undefined8 *)CONCAT44(fVar6,fVar33);
      local_250 = (float *)CONCAT71(local_250._1_7_,param_8);
      local_258 = local_234;
      local_260 = &local_220;
      local_268 = (undefined8 *)CONCAT44(local_268._4_4_,param_3);
      local_270 = (float *)CONCAT44(local_270._4_4_,local_228);
      local_278 = (float *)CONCAT44(local_278._4_4_,param_4);
      FUN_1400ef728(param_1,*(undefined8 *)(param_1 + 8),lVar17 + 0x5578e0,uVar23);
      uVar20 = 0;
    }
  }
  else {
    if (iVar12 == 0x10b6) {
      if (*(char *)(*(longlong *)(param_1 + 8) + 0x1294) == '\x04') goto LAB_1400ed8d7;
      uVar13 = FUN_1400a6ea0();
      uVar13 = FUN_1402a5bcc(uVar13,0x10b6,0);
      lVar17 = FUN_1400a20d8();
      lVar17 = *(longlong *)(lVar17 + 8);
      lVar22 = *(longlong *)(param_1 + 8);
      fVar35 = *(float *)(lVar22 + 0x1304);
      fVar34 = *(float *)(lVar22 + 0x1308);
      if (*(char *)(lVar22 + 0x130d) != '\0') {
        *(undefined4 *)(lVar22 + 0x12c8) = 0x43700000;
      }
      if (((param_9 == 0.0) &&
          (lVar22 = *(longlong *)(param_1 + 8), *(char *)(lVar22 + 0x130d) == '\0')) &&
         ((*(byte *)(lVar22 + 0x1294) < 2 || (cVar8 = FUN_1400d5f0c(lVar22,1), cVar8 != '\0')))) {
        fVar27 = (float)FUN_1402cfcd0();
        fVar26 = *(float *)(param_1 + 0x48);
        fVar28 = (float)FUN_1402d0260();
        local_1d0 = CONCAT44(fVar34 + (fVar28 * 8.0 * *(float *)(param_1 + 0x4c) -
                                      *(float *)(param_1 + 0x4c) * 3.0),
                             fVar35 + fVar27 * 8.0 * fVar26);
        uVar14 = FUN_1401b4b80();
        FUN_1402a6e80(uVar14,&local_220,&local_1d0);
        cVar8 = FUN_1400d5f38(*(undefined8 *)(param_1 + 8));
        if (cVar8 == '\0') {
          cVar8 = FUN_1400d5f4c(*(undefined8 *)(param_1 + 8));
          if ((cVar8 == '\0') || (cVar8 = FUN_1400d5f60(), cVar8 == '\0')) {
            DAT_14040a8b0 = DAT_14040a8b0 + 6.0;
            fVar35 = (float)FUN_14009045c(0x640);
            fVar35 = fVar35 * 6.0 + local_228;
            FUN_14009045c(800);
            fVar34 = (float)FUN_1400904ec();
            fVar34 = fVar34 * 16.0;
          }
          else {
            cVar8 = *(char *)(*(longlong *)(param_1 + 8) + 0x1265);
            iVar10 = (-(uint)(cVar8 != '\0') & 0x14) - 10;
            uVar14 = FUN_1400a2050(iVar10,-cVar8);
            uVar11 = FUN_1400077e8(uVar14);
            iVar12 = FUN_140008a88(uVar11);
            fVar35 = (float)FUN_140091658(800,iVar12 * ((-(uint)(cVar8 != '\0') & 2) - 1) + 400);
            fVar35 = fVar35 * 24.0 + (float)iVar10 + local_228;
            fVar34 = (float)FUN_14009045c(800);
            fVar34 = fVar34 * 24.0;
          }
          fVar34 = fVar34 + (param_3 - 12.0);
        }
        else {
          uVar14 = FUN_1400a2050();
          uVar11 = FUN_1400077e8(uVar14);
          iVar12 = FUN_140008a88(uVar11);
          fVar35 = (float)FUN_140091658(800,iVar12 + 400);
          fVar35 = fVar35 * 24.0 + local_228;
          if (DAT_14040a8b0 < 139.165) {
            DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
          }
          fVar34 = (float)FUN_14009045c(800);
          fVar34 = fVar34 * 24.0 + (param_3 - 12.0);
        }
        local_1d0 = CONCAT44(fVar34,fVar35);
        uVar14 = FUN_1401b4b80();
        lVar22 = FUN_1402a6e80(uVar14,&local_220,&local_1d0);
        DAT_14040a8ac = DAT_14040a8ac + 0x1a;
        local_270 = (float *)CONCAT44(local_270._4_4_,0x40000000);
        local_278 = (float *)CONCAT44(local_278._4_4_,*(undefined4 *)(lVar22 + 4));
        FUN_1400894f0(0xebebebff);
        uVar14 = FUN_1400a2050();
        uVar11 = FUN_1400077e8(uVar14);
        uVar24 = FUN_140008a88(uVar11);
        uVar24 = uVar24 / 100 & 1;
      }
      else {
        fVar26 = (float)FUN_1402cfcd0();
        fVar35 = fVar35 + fVar26 * 8.0 * *(float *)(param_1 + 0x48);
        fVar26 = (float)FUN_1402d0260();
        fVar34 = fVar34 + (fVar26 * 8.0 * *(float *)(param_1 + 0x4c) -
                          *(float *)(param_1 + 0x4c) * 3.0);
      }
      local_220 = (undefined8 *)0x0;
      local_1d0 = CONCAT44(fVar6,fVar33);
      local_1e8 = CONCAT44(fVar34,fVar35);
      bVar21 = *(byte *)(lVar17 + 0x39f7b1);
      bVar2 = *(byte *)(lVar17 + 0x39f7b0);
      uVar14 = FUN_1401b4b80();
      fVar34 = local_234;
      local_240 = 0;
      local_248 = CONCAT31(local_248._1_3_,param_8);
      local_250 = (float *)&local_220;
      local_258 = 0.0;
      local_260 = (undefined8 *)CONCAT44(local_260._4_4_,local_234);
      local_268 = (undefined8 *)CONCAT44(local_268._4_4_,1);
      local_270 = (float *)&local_1d0;
      local_278 = (float *)&local_1e8;
      uVar23 = (ulonglong)bVar21;
      FUN_1402a70d8(uVar14,uVar13,bVar2 + uVar24,uVar23);
      uVar20 = 0;
    }
    fVar35 = local_228;
    if (((int)uVar20 == 0xc8e) && (*(char *)(*(longlong *)(param_1 + 8) + 0x1294) != '\x04')) {
      lVar17 = FUN_1401b4b9c();
      uVar13 = FUN_14019c89c(lVar17 + 200);
      FUN_1400a20d8();
      fVar35 = *(float *)(param_1 + 0x48);
      fVar29 = local_228 - fVar35 * 7.0;
      fVar26 = *(float *)(param_1 + 0x4c);
      fVar27 = *(float *)(*(longlong *)(param_1 + 8) + 0x12c8);
      fVar28 = (float)FUN_1402cfcd0();
      fVar28 = fVar29 + fVar35 * 14.0 * (float)param_8 + fVar28 * 6.0 * fVar33;
      fVar35 = (float)FUN_1402d0260();
      fVar26 = (param_3 - fVar26 * 12.0) + fVar35 * 6.0 * fVar6;
      fVar35 = (float)FUN_1402cfcd0();
      fVar35 = fVar35 * 13.0 * fVar33;
      if (param_8 == 0) {
        fVar28 = fVar28 + fVar35;
        fVar35 = (float)FUN_1402d0260();
        fVar26 = fVar26 + fVar35 * 13.0 * fVar6;
        DAT_14040a8ac = DAT_14040a8ac + 0x16;
      }
      else {
        fVar28 = fVar28 - fVar35;
        fVar35 = (float)FUN_1402d0260();
        fVar26 = fVar26 - fVar35 * 13.0 * fVar6;
      }
      local_220 = (undefined8 *)0x0;
      local_1d0 = CONCAT44(fVar6,fVar33);
      local_1e8 = CONCAT44(fVar26,fVar28);
      uVar14 = FUN_1401b4b80();
      local_240 = 0;
      local_248 = local_248 & 0xffffff00;
      local_250 = (float *)&local_220;
      local_260 = (undefined8 *)CONCAT44(local_260._4_4_,fVar34);
      local_268 = (undefined8 *)CONCAT44(local_268._4_4_,1);
      local_270 = (float *)&local_1d0;
      local_278 = (float *)&local_1e8;
      uVar23 = 0;
      local_258 = (float)(int)(1 - ((uint)param_8 + (uint)param_8)) * fVar27;
      FUN_1402a70d8(uVar14,uVar13,5);
      DAT_14040a8b0 = DAT_14040a8b0 + 4.0;
      fVar35 = local_228;
    }
  }
LAB_1400ed8d7:
  uVar18 = param_1 + 0x48;
  if ((*(uint *)(*(longlong *)(param_1 + 8) + 0x1224) >> 2 & 1) == 0) {
    local_220 = (undefined8 *)CONCAT44(fVar6,fVar33);
    local_268 = &local_220;
    local_270 = (float *)CONCAT71(local_270._1_7_,param_8);
    local_278 = (float *)CONCAT44(local_278._4_4_,fVar34);
    uVar23 = (ulonglong)param_6;
    FUN_1400e0e6c(param_1);
    DAT_14040a8ac = DAT_14040a8ac + 1;
  }
  iVar12 = (int)uVar20;
  if (*(char *)(*(longlong *)(param_1 + 8) + 0x1294) == '\x04') {
    uVar24 = *(uint *)(*(longlong *)(param_1 + 8) + 0x1284);
    if ((uVar24 < 0x26) && ((0x2800008000U >> ((longlong)(int)uVar24 & 0x3fU) & 1) != 0)) {
      return;
    }
    if ((uVar24 == 0x35) && (iVar12 != 0xb5a)) {
      return;
    }
    if (uVar24 == 0x37) {
      return;
    }
    if (uVar24 == 0x52) {
      return;
    }
    if ((uVar24 == 0x3c) && (iVar12 != 0xc8e)) {
      return;
    }
    if ((uVar24 == 0x69) && (iVar12 == 0x1de2)) {
      return;
    }
    if (uVar24 == 0x6f) {
      uVar13 = FUN_1400a20d8();
      lVar17 = FUN_14027b75c(uVar13,uVar20);
      if (*(char *)(lVar17 + 0x6a) != '\0') {
        return;
      }
    }
  }
  if (local_210 == '\0') {
    return;
  }
  uVar13 = FUN_1400a6ea0();
  local_188 = FUN_1402a5bcc(uVar13,uVar20 & 0xffff,0);
  if (DAT_14040a8b0 < 11.458) {
    DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
  }
  uVar13 = FUN_1400a20d8();
  uVar15 = FUN_1402788a8(uVar13,uVar20);
  local_1e8 = uVar15;
  if ((*(byte *)(uVar15 + 0x76) & 1) != 0) {
    local_190 = 1;
    local_1c0 = 0;
    local_270 = (float *)CONCAT44(local_270._4_4_,local_1d8);
    local_278 = (float *)CONCAT71(local_278._1_7_,param_8);
    local_230 = fVar35;
    local_22c = param_3;
    pfVar16 = (float *)FUN_1400aa77c(&local_220,&local_230,&local_1c0,uVar18);
    local_1b8 = *pfVar16;
    local_1b4 = pfVar16[1];
    uVar23 = uVar18;
  }
  uVar24 = 0;
  if (*(int *)(uVar15 + 0x58) == 7) {
LAB_1400edaa4:
    lVar17 = FUN_1400a2050();
    uVar24 = *(uint *)(lVar17 + 0x2ec) / 200;
LAB_1400edabd:
    uVar24 = uVar24 & 1;
  }
  else if (*(int *)(uVar15 + 0x58) == 4) {
    if (*(int *)(uVar15 + 0x10c) == 0) goto LAB_1400edaa4;
    if (*(int *)(uVar15 + 0x58) != 4) goto LAB_1400edac0;
    lVar17 = FUN_1400a2050();
    uVar24 = *(uint *)(lVar17 + 0x2ec) / *(uint *)(uVar15 + 0x10c);
    goto LAB_1400edabd;
  }
LAB_1400edac0:
  bVar21 = local_238;
  lVar17 = *(longlong *)(param_1 + 8);
  if ((*(char *)(lVar17 + 0x1294) == '\x04') && ((iVar12 == 0xac4 || (iVar12 == 0xaf2)))) {
    fVar35 = fVar35 + (float)(int)((uint)local_238 * 8 + -4);
    param_3 = param_3 + -12.0;
    DAT_14040a8b0 = DAT_14040a8b0 + 124274.0;
    local_278 = (float *)CONCAT71(local_278._1_7_,local_238);
    uVar23 = param_1 + 0x48;
    local_228 = fVar35;
    pfVar16 = (float *)FUN_1400aa7f4(&local_220,lVar17,param_3,uVar23);
    local_1b8 = *pfVar16;
    local_1b4 = pfVar16[1];
    DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8b0 + (int)DAT_14040a8a8);
    fVar34 = 0.0;
  }
  else {
    fVar34 = (float)(int)(1 - ((uint)local_238 + (uint)local_238)) * *(float *)(lVar17 + 0x12c8);
  }
  fVar26 = local_234;
  DAT_14040a8b0 = DAT_14040a8b0 + 172646.0;
  if (iVar12 == 0x1ce0) {
    local_220 = (undefined8 *)CONCAT44(fVar6,fVar33);
    local_1d0 = *(longlong *)(*(longlong *)(param_1 + 8) + 0x1304);
    local_268 = (undefined8 *)CONCAT71(local_268._1_7_,bVar21);
    local_270 = (float *)CONCAT44(local_270._4_4_,local_234);
    local_278 = (float *)&local_220;
    FUN_1400f0180(param_1,local_188,uVar15,&local_1d0);
  }
  else if (iVar12 == 0xc34) {
    local_1c0 = local_188;
    DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
    local_230 = (float)(uint)*(byte *)(uVar15 + 0x60);
    local_1d8 = (float)(uint)*(byte *)(uVar15 + 0x61);
    if ((*(int *)(*(longlong *)(param_1 + 8) + 0x1030) - 0x1c00U & 0xfffffffd) == 0) {
      local_220 = local_138;
      local_120 = 0xf;
      local_128 = 0;
      local_138[0]._0_1_ = 0;
      FUN_140004e60(local_138,"game/player_handitem6.rttex",0x1b);
      uVar13 = FUN_1400a6e18();
      FUN_1400a5b5c(uVar13,&local_118,local_138);
      uVar13 = FUN_140008a6c();
      lVar17 = FUN_14006970c(uVar13,&local_118,0);
      if (lVar17 != 0) {
        DAT_14040a8b0 = DAT_14040a8b0 + 95555.2;
        local_1c0 = lVar17;
        FUN_140080d10(lVar17,0);
        DAT_14040a8b0 = DAT_14040a8b0 + 169273.0;
        FUN_1400824f4(lVar17,0x20,0x20);
        lVar17 = FUN_1400a6e18();
        uVar3 = *(uint *)(lVar17 + 0x2ec);
        local_1b0 = 0x600000000;
        uStack_1a8 = 0x600000001;
        local_170 = 0;
        lStack_168 = 0;
        local_160 = 0;
        FUN_1400f08b4(&local_170,&local_1b0,&local_1a0,uVar23 & 0xffffffffffffff00);
        lVar17 = (longlong)
                 (int)((ulonglong)(uVar3 / 0xa0) %
                      (ulonglong)((longlong)(lStack_168 - local_170) >> 3));
        local_230 = *(float *)(local_170 + lVar17 * 8);
        local_1d8 = *(float *)(local_170 + 4 + lVar17 * 8);
        uVar23 = local_170;
        if (local_170 != 0) {
          FUN_140004184(local_170,(longlong)(local_160 - local_170) >> 3,8);
        }
      }
      if (0xf < local_100) {
        FUN_140004184(CONCAT71(uStack_117,local_118),local_100 + 1,1);
      }
      local_100 = 0xf;
      local_108 = 0;
      local_118 = 0;
    }
    if ((*(int *)(*(longlong *)(param_1 + 8) + 0x1030) - 0x1c04U & 0xfffffffd) == 0) {
      local_220 = &local_1b0;
      local_198 = 0xf;
      local_1a0 = 0;
      local_1b0 = local_1b0 & 0xffffffffffffff00;
      FUN_140004e60(&local_1b0,"game/player_handitem6.rttex",0x1b);
      uVar13 = FUN_1400a6e18();
      FUN_1400a5b5c(uVar13,local_138,&local_1b0);
      DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
      uVar13 = FUN_140008a6c();
      lVar17 = FUN_14006970c(uVar13,local_138,0);
      local_1d0 = lVar17;
      if (lVar17 != 0) {
        DAT_14040a8b0 = DAT_14040a8b0 + 114036.0;
        local_1c0 = lVar17;
        FUN_140080d10(lVar17,0);
        DAT_14040a8b0 = DAT_14040a8b0 + 2.0;
        FUN_1400824f4(lVar17,0x20,0x20);
        lVar17 = FUN_1400a6e18();
        local_230 = (float)(*(uint *)(lVar17 + 0x2ec) / 0xa0);
        local_170 = 0x600000000;
        lStack_168 = 0x600000001;
        local_158 = (undefined4 *)0x0;
        lStack_150 = 0;
        local_148 = 0;
        FUN_1400f08b4(&local_158,&local_170,&local_160,uVar23 & 0xffffffffffffff00);
        iVar10 = FUN_1402d3d58();
        puVar7 = local_158;
        if (iVar10 % 100 == 0x34) {
          DAT_14040a8b0 = DAT_14040a8b0 + (float)(int)DAT_14040a8a8;
        }
        local_220 = (undefined8 *)
                    (longlong)
                    (int)((ulonglong)(longlong)(int)local_230 %
                         (ulonglong)(lStack_150 - (longlong)local_158 >> 3));
        local_1d8 = (float)local_158[(longlong)local_220 * 2];
        local_230 = (float)local_158[(longlong)local_220 * 2 + 1];
        fVar35 = *(float *)(*(longlong *)(param_1 + 8) + 0x1304);
        fVar26 = *(float *)(*(longlong *)(param_1 + 8) + 0x1308);
        fVar28 = (float)FUN_1402d0260();
        fVar29 = (float)FUN_14009045c(0xac1);
        fVar27 = *(float *)(param_1 + 0x48);
        fVar30 = (float)FUN_1402cfcd0();
        fVar31 = (float)FUN_14009045c(3000);
        local_208 = 0.0;
        local_204 = 0.0;
        local_1b0 = CONCAT44(fVar26 - ((fVar31 * 4.0 + fVar30 * 8.0) - 4.0) *
                                      *(float *)(param_1 + 0x4c),
                             fVar35 + ((fVar29 * 4.0 + fVar28 * 8.0) - 3.0) * fVar27);
        local_1f8 = fVar33;
        local_1f4 = fVar6;
        uVar13 = FUN_1401b4b80();
        local_240 = 0;
        local_248 = local_248 & 0xffffff00;
        local_250 = &local_208;
        local_258 = 0.0;
        local_260 = (undefined8 *)CONCAT44(local_260._4_4_,local_234);
        local_268 = (undefined8 *)CONCAT44(local_268._4_4_,1);
        local_270 = &local_1f8;
        local_278 = (float *)&local_1b0;
        FUN_1402a70d8(uVar13,local_1d0,local_1d8,local_230);
        *puVar7 = 2;
        puVar7[1] = 6;
        puVar7[2] = 3;
        puVar7[3] = 6;
        local_230 = (float)puVar7[(longlong)local_220 * 2];
        local_1d8 = (float)puVar7[(longlong)local_220 * 2 + 1];
        FUN_140004184(puVar7,local_148 - (longlong)puVar7 >> 3,8);
      }
      if (0xf < local_120) {
        FUN_140004184(CONCAT71(local_138[0]._1_7_,(undefined1)local_138[0]),local_120 + 1,1);
      }
      local_120 = 0xf;
      local_128 = 0;
      local_138[0]._0_1_ = 0;
    }
    fVar35 = *(float *)(*(longlong *)(param_1 + 8) + 0x1304);
    fVar26 = *(float *)(*(longlong *)(param_1 + 8) + 0x1308);
    fVar28 = (float)FUN_14009045c(3000);
    fVar29 = (float)FUN_1402cfcd0();
    fVar27 = *(float *)(param_1 + 0x48);
    fVar30 = (float)FUN_14009045c(0xac1);
    fVar31 = (float)FUN_1402d0260();
    local_204 = fVar26 + ((fVar30 * 4.0 + fVar31 * 8.0) - 3.0) * *(float *)(param_1 + 0x4c);
    local_1b0 = 0;
    local_208 = fVar35 + (fVar28 * 4.0 + fVar29 * 8.0) * fVar27;
    local_1f8 = fVar33;
    local_1f4 = fVar6;
    uVar13 = FUN_1401b4b80();
    local_248 = local_248 & 0xffffff00;
    local_258 = 0.0;
    lVar17 = local_1c0;
    fVar35 = local_1d8;
    fVar28 = local_230;
LAB_1400ee61d:
    fVar26 = local_234;
    local_250 = (float *)&local_1b0;
    local_240 = 0;
    local_260 = (undefined8 *)CONCAT44(local_260._4_4_,local_234);
    local_268 = (undefined8 *)CONCAT44(local_268._4_4_,1);
    local_270 = &local_1f8;
    local_278 = &local_208;
    FUN_1402a70d8(uVar13,lVar17,fVar28,fVar35);
  }
  else {
    cVar8 = FUN_140272198(uVar20);
    if (cVar8 == '\0') {
      if ((((iVar12 != 0x3fc) && (iVar12 != 0x1b7a)) ||
          (lVar17 = *(longlong *)(param_1 + 8), *(char *)(lVar17 + 0x1263) == '\0')) ||
         (*(float *)(lVar17 + 0x123c) < 0.0)) {
        if (iVar12 == 0xa20) {
          DAT_14040a8ac = DAT_14040a8ac + 0x12;
          lVar17 = *(longlong *)(param_1 + 8);
          fVar35 = *(float *)(lVar17 + 0x1304);
          fVar26 = *(float *)(lVar17 + 0x1308);
          fVar27 = *(float *)(lVar17 + 0x12c8);
          fVar28 = (float)FUN_1402cfcd0();
          fVar29 = (float)FUN_1402d0260();
          fVar30 = 17.0;
          if (bVar21 != 0) {
            fVar30 = -17.0;
          }
          fVar31 = (float)FUN_1402cfcd0();
          fVar32 = (float)FUN_1402d0260();
          local_204 = fVar26 + fVar29 * 3.0 * fVar6 + fVar32 * fVar30 * fVar6;
          local_1b0 = 0;
          local_208 = fVar35 + fVar28 * 3.0 * fVar33 + fVar31 * fVar30 * fVar33;
          local_1f8 = fVar33;
          local_1f4 = fVar6;
          uVar13 = FUN_1401b4b80();
          local_248 = CONCAT31(local_248._1_3_,bVar21);
          fVar35 = 0.0;
          fVar28 = 0.0;
          lVar17 = *(longlong *)(param_1 + 0xe8);
          local_258 = (float)(int)((uint)bVar21 * -2 + 1) * fVar27;
          goto LAB_1400ee61d;
        }
        if (((iVar12 == 0x1dde) &&
            (lVar17 = *(longlong *)(param_1 + 8), *(char *)(lVar17 + 0x1294) == '\x04')) &&
           ((*(int *)(lVar17 + 0x1284) == 0x6a && (local_224 == 0)))) {
          local_190 = 5;
          local_1c0 = 0;
          local_248 = 0xc1600000;
          local_250 = (float *)CONCAT44(local_250._4_4_,0xc0e00000);
          local_258 = 15.0;
          local_260 = (undefined8 *)CONCAT44(local_260._4_4_,0x41600000);
          local_268 = (undefined8 *)CONCAT71(local_268._1_7_,1);
          local_270 = (float *)(param_1 + 0x48);
          local_278 = (float *)CONCAT44(local_278._4_4_,*(undefined4 *)(lVar17 + 0x12c8));
          local_230 = fVar35;
          local_22c = param_3;
          pfVar16 = (float *)FUN_1400aa554(&local_220,&local_230,&local_1c0,bVar21);
          local_208 = *pfVar16;
          local_204 = pfVar16[1];
          if (DAT_14040a8b0 < 105.082) {
            DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
          }
          if (bVar21 == 0) {
            fVar35 = 90.0;
          }
          else {
            fVar35 = -90.0;
          }
          fVar34 = fVar34 + fVar35;
          local_1b0 = 0x3f80000000000000;
          uVar1 = *(undefined1 *)(uVar15 + 0x61);
          bVar21 = *(byte *)(uVar15 + 0x60);
          local_1f8 = fVar33;
          local_1f4 = fVar6;
          local_1b8 = local_208;
          local_1b4 = local_204;
          uVar13 = FUN_1401b4b80();
          iVar10 = bVar21 + uVar24 + 2;
          goto LAB_1400ee314;
        }
        cVar8 = FUN_14027c020(uVar20);
        fVar26 = local_234;
        if (cVar8 == '\0') {
          if (iVar12 != 0) {
            DAT_14040a8b0 = DAT_14040a8b0 + 0.0;
            if (iVar12 == 0x5cc) {
              if ((*(char *)(*(longlong *)(param_1 + 8) + 0x1294) == '\x04') &&
                 (iVar10 = FUN_14008c41c(2), iVar10 == 0)) {
                uVar24 = uVar24 + 1;
                goto LAB_1400ee852;
              }
            }
            else {
LAB_1400ee852:
              if (iVar12 == 0x754) {
                if ((*(char *)(*(longlong *)(param_1 + 8) + 0x1263) == '\0') ||
                   (*(float *)(*(longlong *)(param_1 + 8) + 0x123c) < 0.0)) goto LAB_1400ee92b;
                uVar24 = uVar24 + 1;
              }
              if (iVar12 == 0x89c) {
                if ((*(uint *)(*(longlong *)(param_1 + 8) + 0x1224) >> 0x13 & 1) == 0)
                goto LAB_1400ee92b;
                uVar24 = 2;
              }
              if (iVar12 == 0x1be6) {
                if (*(int *)(uVar15 + 0x58) != 7) goto LAB_1400ee92b;
                uVar24 = 0;
              }
              if (iVar12 == 0x20a8) {
                if (*(int *)(uVar15 + 0x58) != 7) goto LAB_1400ee92b;
                uVar24 = 0;
              }
              if (iVar12 == 0x1bb0) {
                if (*(char *)(*(longlong *)(param_1 + 8) + 0x1294) != '\x04') goto LAB_1400ee92b;
                lVar17 = FUN_1400a6e18();
                uVar24 = *(uint *)(lVar17 + 0x2ec) / *(uint *)(uVar15 + 0x10c) & 0x80000001;
                if ((int)uVar24 < 0) {
                  uVar24 = (uVar24 - 1 | 0xfffffffe) + 1;
                }
                DAT_14040a8ac = DAT_14040a8ac + 0x54;
              }
              if (iVar12 == 0x12aa) {
                uVar24 = (uint)(*(char *)(*(longlong *)(param_1 + 8) + 0x1294) == '\x04');
              }
            }
LAB_1400ee92b:
            fVar35 = local_234;
            if ((*(char *)(*(longlong *)(param_1 + 8) + 0x1294) == '\x04') && (iVar12 == 0x12e8)) {
              uVar24 = (uint)(*(float *)(*(longlong *)(param_1 + 8) + 0x12d8) <= 0.1);
            }
            local_230 = local_234;
            bVar21 = SUB41(local_234,0);
            if (((*(uint *)(uVar15 + 0x58) < 0x28) &&
                ((0xc008500000U >> ((longlong)*(int *)(uVar15 + 0x58) & 0x3fU) & 1) != 0)) &&
               (0xe0 < bVar21)) {
              if (DAT_14040a8b0 < 64.7198) {
                DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
              }
              lVar17 = FUN_1400a20d8();
              local_230 = (float)FUN_1400905d4(*(undefined4 *)
                                                ((longlong)(iVar12 + 1) * 0x378 +
                                                 *(longlong *)(lVar17 + 8) + 0xc4),fVar35,0x3f800000
                                              );
            }
            fVar35 = local_230;
            if ((*(int *)(uVar15 + 0x58) == 0x19) && (0xe0 < bVar21)) {
              uVar11 = FUN_1400d9bdc((int)(float)*(int *)(uVar15 + 0x10c));
              local_230 = (float)FUN_1400905d4(uVar11,fVar35,0x3f800000);
              DAT_14040a8ac = DAT_14040a8ac + 1;
            }
            local_1b0 = 0x3f80000000000000;
            local_208 = local_1b8;
            local_204 = local_1b4;
            uVar1 = *(undefined1 *)(uVar15 + 0x61);
            bVar21 = *(byte *)(uVar15 + 0x60);
            local_1f8 = fVar33;
            local_1f4 = fVar6;
            uVar13 = FUN_1401b4b80();
            local_240 = 0;
            local_248 = CONCAT31(local_248._1_3_,local_238);
            local_250 = (float *)&local_1b0;
            local_260 = (undefined8 *)CONCAT44(local_260._4_4_,local_230);
            local_268 = (undefined8 *)CONCAT44(local_268._4_4_,local_190);
            local_270 = &local_1f8;
            local_278 = &local_208;
            local_258 = fVar34;
            FUN_1402a70d8(uVar13,local_188,bVar21 + uVar24,uVar1);
            fVar35 = local_234;
            DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
            fVar26 = local_234;
            if (((*(uint *)(uVar15 + 0x58) < 0x28) &&
                ((0xc008500000U >> ((longlong)*(int *)(uVar15 + 0x58) & 0x3fU) & 1) != 0)) &&
               (0xe0 < SUB41(local_234,0))) {
              lVar17 = FUN_1400a20d8();
              if (DAT_14040a8b0 < 155.016) {
                DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
              }
              fVar26 = (float)FUN_1400905d4(*(undefined4 *)
                                             ((longlong)(iVar12 + 1) * 0x378 +
                                              *(longlong *)(lVar17 + 8) + 200),fVar35,0x3f800000);
              if (*(int *)(local_1e8 + 0x58) == 0x26) {
                fVar26 = fVar35;
              }
              local_1b0 = 0x3f80000000000000;
              local_208 = local_1b8;
              local_204 = local_1b4;
              uVar1 = *(undefined1 *)(local_1e8 + 0x61);
              bVar21 = *(byte *)(local_1e8 + 0x60);
              local_1f8 = fVar33;
              local_1f4 = fVar6;
              uVar13 = FUN_1401b4b80();
              local_240 = 0;
              local_248 = CONCAT31(local_248._1_3_,local_238);
              local_250 = (float *)&local_1b0;
              local_260 = (undefined8 *)CONCAT44(local_260._4_4_,fVar26);
              local_268 = (undefined8 *)CONCAT44(local_268._4_4_,local_190);
              local_270 = &local_1f8;
              local_278 = &local_208;
              local_258 = fVar34;
              FUN_1402a70d8(uVar13,local_188,bVar21 + uVar24 + 1,uVar1);
              uVar15 = local_1e8;
              fVar26 = local_234;
            }
          }
        }
        else {
          DAT_14040a8ac = DAT_14040a8ac + 0x1f;
          if (*(char *)(*(longlong *)(param_1 + 8) + 0x1267) == '\0') {
            local_208 = (fVar35 - *(float *)(param_1 + 0x48) * 7.0) +
                        *(float *)(param_1 + 0x48) * 14.0 * (float)bVar21;
            local_204 = param_3 - *(float *)(param_1 + 0x4c) * 14.0;
            goto LAB_1400ee2e7;
          }
        }
      }
      else {
        fVar35 = *(float *)(lVar17 + 0x1304);
        fVar26 = *(float *)(lVar17 + 0x1308);
        fVar29 = (float)FUN_1402cfcd0();
        fVar27 = *(float *)(param_1 + 0x48);
        fVar28 = *(float *)(param_1 + 0x4c);
        fVar30 = (float)FUN_1402d0260();
        local_204 = fVar26 + (fVar30 * 8.0 * fVar28 - fVar28 * 3.0);
        local_1b0 = 0x3f80000000000000;
        uVar1 = *(undefined1 *)(uVar15 + 0x61);
        bVar21 = *(byte *)(uVar15 + 0x60);
        local_208 = fVar35 + fVar29 * 8.0 * fVar27;
        local_1f8 = fVar33;
        local_1f4 = fVar6;
        uVar13 = FUN_1401b4b80();
        local_240 = 0;
        local_248 = CONCAT31(local_248._1_3_,local_238);
        local_250 = (float *)&local_1b0;
        local_258 = 0.0;
        local_260 = (undefined8 *)CONCAT44(local_260._4_4_,local_234);
        local_268 = (undefined8 *)CONCAT44(local_268._4_4_,1);
        local_270 = &local_1f8;
        local_278 = &local_208;
        FUN_1402a70d8(uVar13,local_188,bVar21 + uVar24 + 1,uVar1);
        fVar26 = local_234;
      }
    }
    else {
      DAT_14040a8ac = DAT_14040a8ac + 0x34;
      local_278 = (float *)((ulonglong)local_278._4_4_ << 0x20);
      FUN_1400ad008(*(longlong *)(param_1 + 8),&local_1c0,*(longlong *)(param_1 + 8) + 0x132c,
                    0xc1400000);
      local_208 = (float)local_1c0;
      local_204 = local_1c0._4_4_;
LAB_1400ee2e7:
      local_1b0 = 0x3f80000000000000;
      uVar1 = *(undefined1 *)(uVar15 + 0x61);
      iVar10 = *(byte *)(uVar15 + 0x60) + uVar24;
      local_1f8 = fVar33;
      local_1f4 = fVar6;
      uVar13 = FUN_1401b4b80();
LAB_1400ee314:
      local_240 = 0;
      local_248 = CONCAT31(local_248._1_3_,local_238);
      local_250 = (float *)&local_1b0;
      local_260 = (undefined8 *)CONCAT44(local_260._4_4_,local_234);
      local_268 = (undefined8 *)CONCAT44(local_268._4_4_,5);
      local_270 = &local_1f8;
      local_278 = &local_208;
      local_258 = fVar34;
      FUN_1402a70d8(uVar13,local_188,iVar10,uVar1);
      fVar26 = local_234;
    }
  }
  fVar27 = -7.0;
  if (((*(int *)(uVar15 + 0x58) == 0x13) || (*(int *)(uVar15 + 0x58) == 0x2d)) ||
     (param_8 = local_238, iVar12 == 0x1a64)) {
    iVar10 = 0x9c4;
    if (iVar12 != 0x1a64) {
      iVar10 = *(int *)(uVar15 + 0x10c);
    }
    uVar13 = FUN_1400a2050();
    uVar11 = FUN_1400077e8(uVar13);
    iVar12 = FUN_140008a88(uVar11);
    fVar35 = (float)FUN_140091658(iVar10,iVar10 / 10 + iVar12 + (iVar10 / 0xd) * 10);
    DAT_14040a8b0 = DAT_14040a8b0 + 0.0;
    local_1b0 = 0x3f80000000000000;
    local_208 = local_1b8;
    local_204 = local_1b4;
    uVar1 = *(undefined1 *)(local_1e8 + 0x61);
    bVar21 = *(byte *)(local_1e8 + 0x60);
    local_1f8 = fVar33;
    local_1f4 = fVar6;
    uVar13 = FUN_1401b4b80();
    param_8 = local_238;
    local_240 = 0;
    local_248 = CONCAT31(local_248._1_3_,local_238);
    local_250 = (float *)&local_1b0;
    local_260 = (undefined8 *)
                CONCAT44(local_260._4_4_,
                         ((((int)fVar26 >> 0x18) * 0x100 + ((int)fVar26 >> 0x10 & 0xffU)) * 0x100 +
                         ((int)fVar26 >> 8 & 0xffU)) * 0x100 - (int)((fVar35 + 1.0) * 0.5 * -255.0))
    ;
    local_268 = (undefined8 *)CONCAT44(local_268._4_4_,local_190);
    local_270 = &local_1f8;
    local_278 = &local_208;
    local_258 = fVar34;
    FUN_1402a70d8(uVar13,local_188,bVar21 + uVar24 + 1,uVar1);
    DAT_14040a8b0 = DAT_14040a8b0 + 7.0;
  }
  cVar8 = FUN_14027c864(uVar20);
  fVar35 = local_228;
  if ((cVar8 != '\0') && (*(char *)(*(longlong *)(param_1 + 8) + 0x1294) == '\x11')) {
    FUN_1400ace38(*(longlong *)(param_1 + 8),&local_1d8,1,0x41400000);
    lVar17 = *(longlong *)(param_1 + 8);
    local_1e8 = CONCAT44((*(float *)(lVar17 + 0x124c) + *(float *)(lVar17 + 0x1244)) * 0.5,
                         (*(float *)(lVar17 + 0x1248) + *(float *)(lVar17 + 0x1240)) * 0.5);
    uVar13 = FUN_14000f160(&local_220,&local_1e8);
    uVar14 = FUN_1401b4bb8();
    uVar13 = FUN_14029f384(uVar14,uVar13);
    FUN_14028f920(uVar13,&local_230);
    if (param_8 == 0) {
      local_230 = local_230 + 32.0;
    }
    else {
      local_230 = local_230 + -32.0;
      DAT_14040a8ac = DAT_14040a8ac + 9;
    }
    cVar8 = FUN_1400ace28(*(undefined8 *)(param_1 + 8),0x1b54);
    if ((cVar8 == '\0') ||
       (lVar17 = FUN_1402461bc(*(undefined8 *)(*(longlong *)(param_1 + 8) + 0x15d0)),
       ((byte)((ushort)*(undefined2 *)(lVar17 + 8) >> 10) & 1) == 0)) {
      bVar5 = false;
    }
    DAT_14040a8b0 = DAT_14040a8b0 + 1.0;
    if (!bVar5) {
      fVar27 = 25.0;
    }
    local_22c = local_22c + fVar27;
    fVar35 = (float)FUN_14009045c(5000);
    local_230 = local_230 + fVar35 * 7.0;
    DAT_14040a8b0 = DAT_14040a8b0 + 0.0;
    fVar35 = (float)FUN_14009045c(0xdac);
    local_22c = local_22c + fVar35 * 3.0;
    fVar35 = *(float *)(*(longlong *)(param_1 + 8) + 0x129c);
    if (fVar35 < 0.5) {
      local_230 = (1.0 - (fVar35 + fVar35)) * local_1d8 + local_230 * fVar35 + local_230 * fVar35;
      fVar35 = *(float *)(*(longlong *)(param_1 + 8) + 0x129c);
      local_22c = (1.0 - (fVar35 + fVar35)) * local_1d4 + local_22c * fVar35 + local_22c * fVar35;
    }
    uVar11 = 0xffffffff;
    if (param_9 == 1.79366e-43) {
      uVar11 = 0x80;
      local_1d8 = local_1d8 + -4.0;
      if (DAT_14040a8b0 < 27.7342) {
        DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
      }
      local_1d4 = local_1d4 + 4.0;
      local_230 = local_230 + -4.0;
      local_22c = local_22c + 4.0;
    }
    local_1b0 = 0x3f000000;
    local_208 = local_230;
    local_204 = local_22c;
    local_1f8 = fVar33;
    local_1f4 = fVar6;
    lVar17 = FUN_1401b4b9c();
    fVar35 = (float)FUN_14009045c(2000);
    fVar34 = (float)FUN_14009045c(600);
    uVar13 = FUN_14019c89c(lVar17 + 200);
    uVar14 = FUN_1401b4b80();
    local_240 = 0;
    local_248 = CONCAT31(local_248._1_3_,param_8);
    local_250 = (float *)&local_1b0;
    local_260 = (undefined8 *)CONCAT44(local_260._4_4_,uVar11);
    local_268 = (undefined8 *)CONCAT44(local_268._4_4_,1);
    local_270 = &local_1f8;
    local_278 = &local_208;
    local_258 = fVar35 * 10.0;
    FUN_1402a70d8(uVar14,uVar13,(0.0 < fVar34) + '\x03',8);
    local_1b0 = CONCAT44(local_1d4,local_1d8);
    uVar13 = FUN_1401b4b80();
    pfVar16 = (float *)FUN_1402a6e80(uVar13,&local_220,&local_1b0);
    local_1d8 = *pfVar16;
    local_1d4 = pfVar16[1];
    local_1b0 = CONCAT44(local_22c,local_230);
    uVar13 = FUN_1401b4b80();
    pfVar16 = (float *)FUN_1402a6e80(uVar13,&local_220,&local_1b0);
    local_230 = *pfVar16;
    local_22c = pfVar16[1];
    if (param_9 == 0.0) {
      uVar11 = 0xcddddfff;
    }
    local_270 = (float *)CONCAT44(local_270._4_4_,0x40000000);
    local_278 = (float *)CONCAT44(local_278._4_4_,local_22c);
    FUN_1400894f0(uVar11);
    fVar35 = local_228;
  }
LAB_1400ef155:
  fVar34 = -90.0;
  lVar17 = *(longlong *)(*(longlong *)(param_1 + 8) + 0x15d0);
  if ((lVar17 != 0) && (*(byte *)(lVar17 + 0x31e) < 6)) {
    uVar13 = FUN_1400a6ea0();
    uVar13 = FUN_1402a5bcc(uVar13,0x670,0);
    if (*(char *)(*(longlong *)(*(longlong *)(param_1 + 8) + 0x15d0) + 0x31e) == '\x05') {
      uVar13 = FUN_1400a6ea0();
      uVar13 = FUN_1402a5bcc(uVar13,0x1768,0);
    }
    if (param_9 == 0.0) {
      if (*(char *)(*(longlong *)(*(longlong *)(param_1 + 8) + 0x15d0) + 0x31e) == '\x05') {
        param_9 = -NAN;
      }
      else {
        param_9 = (float)FUN_140270fc4();
      }
    }
    local_1e8._0_4_ = local_178;
    local_1e8._4_4_ = fStack_174;
    fVar26 = (float)((uint)param_8 * 0xe) + (fVar35 - 7.0);
    param_3 = param_3 - 14.0;
    fVar35 = (float)(int)((uint)param_8 * -2 + 1) * *(float *)(*(longlong *)(param_1 + 8) + 0x12c8);
    if (*(char *)(*(longlong *)(*(longlong *)(param_1 + 8) + 0x15d0) + 0x31e) == '\x05') {
      uVar14 = FUN_1400a20d8();
      lVar17 = FUN_1402788a8(uVar14,0x176c);
      DAT_14040a8b0 = DAT_14040a8b0 + 19879.3;
      local_180 = (uint)*(byte *)(lVar17 + 0x60);
      uVar25 = *(undefined1 *)(lVar17 + 0x61);
      local_1e8._0_4_ = fVar33 * 0.5;
      local_1e8._4_4_ = fVar6 * 0.5;
      if (param_8 == 0) {
        fVar33 = 18.0;
      }
      else {
        fVar33 = -18.0;
      }
      local_1c0 = CONCAT44(0xc1200000,fVar33);
      fVar26 = fVar26 + fVar33;
      param_3 = param_3 + -10.0;
      DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
      if (param_8 == 0) {
        fVar34 = 90.0;
      }
      fVar35 = fVar35 + fVar34;
    }
    local_1b0 = 0x3f80000000000000;
    local_1f8 = (float)local_1e8;
    local_1f4 = local_1e8._4_4_;
    local_208 = fVar26;
    local_204 = param_3;
    uVar14 = FUN_1401b4b80();
    local_240 = 0;
    local_248 = CONCAT31(local_248._1_3_,param_8);
    local_250 = (float *)&local_1b0;
    local_260 = (undefined8 *)CONCAT44(local_260._4_4_,param_9);
    local_268 = (undefined8 *)CONCAT44(local_268._4_4_,5);
    local_270 = &local_1f8;
    local_278 = &local_208;
    local_258 = fVar35;
    FUN_1402a70d8(uVar14,uVar13,local_180,uVar25);
  }
  return;
}


