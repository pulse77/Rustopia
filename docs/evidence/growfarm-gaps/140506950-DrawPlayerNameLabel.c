
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Type propagation algorithm not settling */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Name proposed from Android 4.13 0x11762a4 (high, score 16.04, anchor): str:`9*Present Goblin*`` |
   str:game/busy_brb.rttex | str:game/busy_chatting.rttex | str:game/tile_grid_overlay.rttex
   A match, not a confirmed fact; verify before relying on it. */

void NetAvatar::DrawPlayerNameLabel(longlong param_1)

{
  longlong *plVar1;
  bool bVar2;
  byte bVar3;
  char cVar4;
  short sVar5;
  undefined2 uVar6;
  undefined4 uVar7;
  uint uVar8;
  int iVar9;
  int iVar10;
  undefined8 uVar11;
  longlong lVar12;
  undefined8 uVar13;
  float *pfVar14;
  char *******pppppppcVar15;
  undefined8 *puVar16;
  undefined8 *puVar17;
  longlong *plVar18;
  longlong lVar19;
  ulonglong uVar20;
  ulonglong uVar21;
  ulonglong uVar22;
  undefined8 uVar23;
  int iVar24;
  char *******pppppppcVar25;
  ulonglong uVar26;
  longlong *plVar27;
  float fVar28;
  undefined4 uVar29;
  uint uVar30;
  bool bVar31;
  float fVar32;
  float fVar33;
  float fVar34;
  float fVar35;
  float fVar36;
  undefined1 auStack_278 [32];
  ulonglong uStack_258;
  float *pfStack_250;
  undefined8 *puStack_248;
  ulonglong uStack_240;
  float fStack_238;
  undefined8 *puStack_230;
  uint uStack_228;
  undefined1 uStack_220;
  ulonglong uStack_218;
  undefined4 uStack_210;
  undefined4 uStack_208;
  float fStack_1f8;
  float fStack_1f4;
  undefined8 uStack_1f0;
  float fStack_1e8;
  float fStack_1e4;
  undefined1 uStack_1e0;
  float fStack_1d8;
  float fStack_1d4;
  float fStack_1d0;
  float fStack_1cc;
  float fStack_1c8;
  float fStack_1c4;
  char *pcStack_1c0;
  undefined8 uStack_1b8;
  undefined8 uStack_1b0;
  undefined8 uStack_1a8;
  undefined8 uStack_198;
  undefined8 uStack_190;
  ulonglong uStack_188;
  ulonglong uStack_180;
  char *******apppppppcStack_178 [2];
  ulonglong uStack_168;
  ulonglong uStack_160;
  char *******pppppppcStack_158;
  undefined8 uStack_150;
  ulonglong uStack_148;
  ulonglong uStack_140;
  char *pcStack_138;
  undefined8 uStack_130;
  undefined8 uStack_128;
  ulonglong uStack_120;
  undefined8 auStack_118 [2];
  undefined8 uStack_108;
  ulonglong uStack_100;
  undefined1 uStack_f8;
  undefined7 uStack_f7;
  undefined8 uStack_e8;
  ulonglong uStack_e0;
  ulonglong uStack_d8;
  
  uStack_d8 = DAT_141a6bc80 ^ (ulonglong)auStack_278;
  uVar22 = 0;
  uVar29 = 0;
  uStack_1f0 = uStack_1f0 & 0xffffffff00000000;
  if (*(longlong *)(param_1 + 0x128) == 0) {
    uVar11 = FUN_140394930();
    bVar3 = FUN_140394fc0(uVar11,0x80);
    *(byte *)(param_1 + 0x3771) = bVar3 ^ 1;
  }
  if (((*(longlong *)(param_1 + 0x128) != 0) &&
      (lVar12 = FUN_14054de20(), *(longlong *)(lVar12 + 0x110) != 0)) &&
     (lVar12 = FUN_14054de20(), *(longlong *)(*(longlong *)(lVar12 + 0x110) + 0x318) != 0)) {
    lVar12 = FUN_14054de20();
    sVar5 = FUN_140696020(*(undefined8 *)(*(longlong *)(lVar12 + 0x110) + 0x318));
    if (sVar5 == 0x12c2) {
      uVar11 = FUN_14054de20();
      lVar12 = GameLogicComponent::GetLocalPlayer(uVar11);
      if ((lVar12 != 0) &&
         (lVar12 = FUN_14054de20(),
         *(longlong *)(*(longlong *)(*(longlong *)(lVar12 + 0x110) + 0x318) + 0x78) != 0)) {
        lVar12 = FUN_14054de20();
        uVar11 = *(undefined8 *)(*(longlong *)(*(longlong *)(lVar12 + 0x110) + 0x318) + 0x78);
        uVar13 = FUN_14054de20();
        lVar12 = GameLogicComponent::GetLocalPlayer(uVar13);
        cVar4 = TileExtra::HasKeyToLock(uVar11,*(undefined4 *)(lVar12 + 0x144),0,1);
        if (cVar4 != '\0') {
          FUN_1405324d0(param_1,&fStack_1d8);
          uVar11 = FUN_14044f930();
          pfVar14 = (float *)FUN_14044f950(uVar11,&pcStack_138);
          if (((fStack_1d0 < *pfVar14 || fStack_1d0 == *pfVar14) || (pfVar14[2] <= fStack_1d8)) ||
             ((fStack_1cc < pfVar14[1] || fStack_1cc == pfVar14[1] || (pfVar14[3] <= fStack_1d4))))
          {
            uVar11 = FUN_14044f930();
            FUN_14044f950(uVar11,&uStack_198);
            uStack_1f0 = CONCAT44((fStack_1d4 + fStack_1cc) * 0.5,(fStack_1d8 + fStack_1d0) * 0.5);
            FUN_140d5d1a0(&pcStack_138,&uStack_1f0);
            uStack_1f0 = CONCAT44((fStack_1d4 + fStack_1cc) * 0.5,(fStack_1d8 + fStack_1d0) * 0.5);
            uVar11 = FUN_14044f930();
            pfVar14 = (float *)FUN_14044f950(uVar11,&pcStack_138);
            uStack_198 = (undefined8 *)
                         CONCAT44((pfVar14[3] + pfVar14[1]) * 0.5,(pfVar14[2] + *pfVar14) * 0.5);
            fVar32 = (float)FUN_140cff6a0(&uStack_198,&uStack_1f0);
            lVar12 = FUN_14046c180();
            uVar11 = FUN_1409d1be0(lVar12 + 0x1a8);
            uStack_1f0 = 0;
            lVar12 = FUN_14044f930();
            uStack_198 = *(undefined8 **)(lVar12 + 0x28);
            FUN_141211800();
            FUN_1412111e0();
            uStack_208 = 2;
            uStack_210 = 0;
            uStack_218 = 0;
            uStack_220 = 0;
            uStack_228 = uStack_228 & 0xffffff00;
            puStack_230 = &uStack_1f0;
            uStack_240 = CONCAT44(uStack_240._4_4_,0xffffffff);
            puStack_248 = (undefined8 *)CONCAT71(puStack_248._1_7_,1);
            pfStack_250 = (float *)&uStack_198;
            uStack_258 = CONCAT44(uStack_258._4_4_,0xb);
            fStack_238 = fVar32;
            FUN_140cce9b0(uVar11);
          }
        }
      }
    }
  }
  if ((*(uint *)(param_1 + 400) & 0x100000) != 0) {
    lVar12 = FUN_14046c180();
    lVar12 = FUN_1409d1be0(lVar12 + 0x1a8);
    *(undefined4 *)(lVar12 + 0x34) = 1;
    uVar11 = FUN_14044f930();
    uStack_198 = (undefined8 *)0x0;
    uVar13 = FUN_1403949d0();
    uVar7 = FUN_14081d020(uVar13);
    uVar8 = FUN_14081d340(uVar7);
    fStack_1d8 = 3.0;
    fStack_1d4 = 3.0;
    pfVar14 = (float *)FUN_140532570(param_1,&pppppppcStack_158);
    uStack_1f0 = CONCAT44((pfVar14[3] + pfVar14[1]) * 0.5,(pfVar14[2] + *pfVar14) * 0.5);
    uStack_258 = FUN_140d5d1a0(&pcStack_138,&uStack_1f0);
    uStack_210 = 2;
    uStack_218 = uStack_218 & 0xffffffff00000000;
    uStack_220 = 0;
    uStack_228 = uStack_228 & 0xffffff00;
    puStack_230 = &uStack_198;
    uStack_240 = CONCAT44(uStack_240._4_4_,0xffffff64);
    puStack_248 = (undefined8 *)CONCAT71(puStack_248._1_7_,1);
    pfStack_250 = &fStack_1d8;
    fStack_238 = ((float)(uVar8 % 10000) * 360.0) / 5000.0;
    FUN_14044ff50(uVar11,lVar12,4,7);
    *(undefined4 *)(lVar12 + 0x34) = 2;
  }
  FUN_140045e70(apppppppcStack_178,param_1 + 0x28);
  pppppppcVar15 = apppppppcStack_178[0];
  uVar20 = uStack_160;
  if (*(short *)(param_1 + 0x2cc) == 0x10a4) {
    if (uStack_160 < 0x14) {
      if (0x7fffffffffffffff - (uStack_160 >> 1) < uStack_160) {
        uVar20 = 0x7fffffffffffffff;
      }
      else {
        uVar21 = uStack_160 + (uStack_160 >> 1);
        uVar20 = 0x1f;
        if (0x1f < uVar21) {
          uVar20 = uVar21;
        }
      }
      pppppppcVar15 = (char *******)FUN_140041e90(uVar20 + 1);
      uStack_168 = 0x14;
      *pppppppcVar15 = (char ******)0x65736572502a3960;
      pppppppcVar15[1] = (char ******)0x696c626f4720746e;
      *(undefined4 *)(pppppppcVar15 + 2) = 0x60602a6e;
      *(char *)((longlong)pppppppcVar15 + 0x14) = '\0';
      if (0xf < uStack_160) {
        if ((0xfff < uStack_160 + 1) &&
           (uStack_160 = uVar20,
           (char *)0x1f <
           (char *)((longlong)apppppppcStack_178[0] + (-8 - (longlong)apppppppcStack_178[0][-1]))))
        goto LAB_140509cf2;
        uStack_160 = uVar20;
        thunk_FUN_14127bc10();
        uVar20 = uStack_160;
      }
    }
    else {
      pppppppcVar15 = (char *******)apppppppcStack_178;
      if (0xf < uStack_160) {
        pppppppcVar15 = apppppppcStack_178[0];
      }
      uStack_168 = 0x14;
      FUN_14140db20(pppppppcVar15,"`9*Present Goblin*``",0x14);
      *(char *)((longlong)pppppppcVar15 + 0x14) = '\0';
      pppppppcVar15 = apppppppcStack_178[0];
      uVar20 = uStack_160;
    }
  }
  uStack_160 = uVar20;
  apppppppcStack_178[0] = pppppppcVar15;
  if (((*(longlong *)(param_1 + 0x128) == 0) && (*(char *)(param_1 + 0x323) != '\0')) &&
     (0 < *(int *)(param_1 + 0x328))) {
    if (*(int *)(param_1 + 0x328) < 2) {
      if (0x7fffffffffffffff - uStack_168 < 0x11) {
                    /* WARNING: Subroutine does not return */
        FUN_1400661d0();
      }
      pppppppcVar15 = (char *******)apppppppcStack_178;
      if (0xf < uStack_160) {
        pppppppcVar15 = apppppppcStack_178[0];
      }
      puStack_248 = (undefined8 *)0x11;
      pfStack_250 = (float *)0x1415f6dc0;
      uStack_258 = uStack_168;
      FUN_1404fb3d0(auStack_118,uStack_1e0,apppppppcStack_178,pppppppcVar15);
      FUN_1401d6330(apppppppcStack_178,auStack_118);
      puVar16 = auStack_118;
    }
    else {
      uVar11 = FUN_14014f720(&uStack_198);
      if (0x7fffffffffffffff - uStack_168 < 4) {
                    /* WARNING: Subroutine does not return */
        FUN_1400661d0();
      }
      pppppppcVar15 = (char *******)apppppppcStack_178;
      if (0xf < uStack_160) {
        pppppppcVar15 = apppppppcStack_178[0];
      }
      puStack_248 = (undefined8 *)0x4;
      pfStack_250 = (float *)&UNK_1415f6db4;
      uStack_258 = uStack_168;
      FUN_1404fb3d0(&pcStack_138,uStack_1e0,apppppppcStack_178,pppppppcVar15);
      FUN_14038df30(auStack_118,uStack_1e0,&pcStack_138,uVar11);
      puVar16 = (undefined8 *)FUN_1401b3f20(auStack_118,&UNK_1415f6da8,9);
      pppppppcStack_158 = (char *******)*puVar16;
      uStack_150 = puVar16[1];
      uStack_148 = puVar16[2];
      uStack_140 = puVar16[3];
      puVar16[2] = 0;
      puVar16[3] = 0xf;
      *(undefined1 *)puVar16 = 0;
      FUN_1401d6330(apppppppcStack_178,&pppppppcStack_158);
      if (0xf < uStack_140) {
        FUN_140241620(&pppppppcStack_158,pppppppcStack_158);
      }
      FUN_140066150(auStack_118);
      FUN_140066150(&pcStack_138);
      puVar16 = &uStack_198;
    }
    FUN_140066150(puVar16);
  }
  bVar31 = false;
  if (uStack_168 < 5) goto LAB_140509b6f;
  uVar20 = uStack_140;
  pppppppcVar15 = pppppppcStack_158;
  if (uStack_168 < 0xc) {
LAB_140507212:
    bVar2 = false;
  }
  else {
    pppppppcStack_158 = (char *******)0x0;
    uStack_150 = 0;
    uStack_148 = 0;
    uStack_140 = 0;
    if (uStack_168 < uStack_168 - 0xc) {
                    /* WARNING: Subroutine does not return */
      FUN_1401b3d80();
    }
    pppppppcVar15 = (char *******)apppppppcStack_178;
    if (0xf < uStack_160) {
      pppppppcVar15 = apppppppcStack_178[0];
    }
    FUN_14014c7b0(&pppppppcStack_158,(char *)((longlong)pppppppcVar15 + (uStack_168 - 0xc)),0xc);
    uVar20 = uStack_140;
    pppppppcVar15 = pppppppcStack_158;
    bVar31 = true;
    pppppppcVar25 = (char *******)&pppppppcStack_158;
    if (0xf < uStack_140) {
      pppppppcVar25 = pppppppcStack_158;
    }
    if ((uStack_148 != 0xc) || (iVar9 = FUN_14140e560(pppppppcVar25," of Legend``",0xc), iVar9 != 0)
       ) goto LAB_140507212;
    bVar2 = true;
  }
  if ((bVar31) && (0xf < uVar20)) {
    FUN_140241620(&pppppppcStack_158,pppppppcVar15,uVar20);
  }
  cVar4 = FUN_140d0f220();
  if ((cVar4 == '\0') && (cVar4 = FUN_1405ba9f0(), cVar4 == '\0')) {
    FUN_140d0f190();
  }
  if (*(char *)(param_1 + 0x3771) != '\0') {
    puVar17 = (undefined8 *)GuildRoleToShortString(auStack_118,*(undefined4 *)(param_1 + 0xa4));
    puVar16 = puVar17 + 2;
    if (0xf < (ulonglong)puVar17[3]) {
      puVar17 = (undefined8 *)*puVar17;
    }
    FUN_1401b3f20(apppppppcStack_178,puVar17,*puVar16);
    FUN_140066150(auStack_118);
  }
  fVar28 = (float)(*(uint *)(param_1 + 400) & 0x1000000);
  fVar32 = 1.0;
  fStack_1d8 = fVar28;
  fVar33 = (float)FUN_140c6cef0(0);
  cVar4 = FUN_1405ba9f0();
  if ((cVar4 == '\0') && (iVar9 = FUN_140d0f190(), 0x8fc < iVar9)) {
    fVar33 = (float)FUN_140c6cf90(0);
  }
  if (*(char *)(param_1 + 0x2988) == '\n') {
    fVar35 = *(float *)(param_1 + 0x2984);
    fVar36 = *(float *)(param_1 + 0x2980);
  }
  else {
    fVar35 = *(float *)(param_1 + 0x14) * 0.5 + *(float *)(param_1 + 0xc);
    fVar36 = *(float *)(param_1 + 0x10) * 0.5 + *(float *)(param_1 + 8);
  }
  fVar35 = fVar35 - 32.0;
  uVar8 = *(uint *)(param_1 + 400);
  if (((uVar8 >> 0x10 & 1) == 0) &&
     (((*(short *)(param_1 + 0x2ce) == 0x2ef2 && ((*(uint *)(param_1 + 0x198) & 0x200000) != 0)) ||
      ((*(short *)(param_1 + 0x2d4) == 0x33a4 && ((*(uint *)(param_1 + 0x198) & 0x100000) != 0))))))
  {
    fVar35 = fVar35 - 18.0;
  }
  else if (*(short *)(param_1 + 0x2c6) != 0x2740) {
    if ((*(short *)(param_1 + 0x2c6) == 0x6f4) && ((uVar8 >> 0x10 & 1) == 0)) {
      fVar35 = fVar35 + -24.0;
LAB_1405073ff:
      if (*(short *)(param_1 + 0x2ce) == 0x2ef2) {
        uVar8 = *(uint *)(param_1 + 400);
        goto LAB_140507413;
      }
    }
    else {
      if (*(short *)(param_1 + 0x2ce) != 0x1876) goto LAB_1405073ff;
LAB_140507413:
      if ((uVar8 & 0x10000) == 0) {
        fVar35 = fVar35 + -16.0;
      }
    }
    if ((*(short *)(param_1 + 0x2ca) == 0x2b84) && ((*(uint *)(param_1 + 400) & 0x10000) == 0)) {
      fVar35 = fVar35 + -32.0;
    }
    if (*(short *)(param_1 + 0x2d4) == 0x2c36) {
      fVar35 = fVar35 + -10.0;
    }
    if (((*(short *)(param_1 + 0x2ca) + 0xd3d6U & 0xfffd) == 0) &&
       ((*(uint *)(param_1 + 400) & 0x10000) == 0)) {
      fVar35 = fVar35 + -18.0;
    }
    if (((((*(short *)(param_1 + 0x2d4) + 0xd21aU & 0xfffd) == 0) ||
         (*(short *)(param_1 + 0x2c6) == 0x305a)) || (*(short *)(param_1 + 0x2d2) == 0x3408)) &&
       ((*(uint *)(param_1 + 400) & 0x10000) == 0)) {
      fVar35 = fVar35 + -12.0;
    }
    if (*(short *)(param_1 + 0x2c4) == 0x2cca) {
      fVar35 = fVar35 + -16.0;
    }
    if ((*(short *)(param_1 + 0x2d0) == 0x2d4a) ||
       (((*(short *)(param_1 + 0x2ce) == 0x1568 && (*(short *)(param_1 + 0x2c6) == 0x156c)) &&
        ((*(short *)(param_1 + 0x2ca) == 0x156e &&
         ((*(short *)(param_1 + 0x2cc) == 0x1570 && (*(short *)(param_1 + 0x2d2) == 0x156a)))))))) {
      fVar35 = fVar35 + -16.0;
    }
  }
  plVar18 = *(longlong **)(param_1 + 0x32a0);
  for (plVar27 = *(longlong **)(param_1 + 0x3298); plVar27 != plVar18; plVar27 = plVar27 + 1) {
    plVar1 = (longlong *)*plVar27;
    if (plVar1 != (longlong *)0x0) {
      fVar34 = (float)(**(code **)(*plVar1 + 0x3e0))(plVar1,param_1 + 0x368);
      fVar35 = fVar35 - fVar34;
    }
  }
  lVar12 = FUN_1403949d0();
  FUN_1407a1f50(lVar12 + 0x358,&fStack_1e8,apppppppcStack_178,fVar33);
  fVar34 = fStack_1e8 * 0.5;
  if (1.5 < fVar33) {
    fVar34 = fStack_1e8 * 0.2;
  }
  if (fVar34 <= fVar36 + 0.0) {
    fVar34 = fVar36 + 0.0;
  }
  lVar12 = FUN_1406c2f70();
  if ((float)*(int *)(lVar12 + 8) * 32.0 - fStack_1e8 * 0.5 < fVar34) {
    lVar12 = FUN_1406c2f70();
    fVar34 = (float)*(int *)(lVar12 + 8) * 32.0 - fStack_1e8 * 0.5;
  }
  fVar36 = fStack_1e4;
  if (fStack_1e4 <= fVar35) {
    fVar36 = fVar35;
  }
  lVar12 = FUN_1406c2f70();
  if ((float)*(int *)(lVar12 + 0xc) * 32.0 - fStack_1e4 * 0.5 < fVar36) {
    lVar12 = FUN_1406c2f70();
    fVar36 = (float)*(int *)(lVar12 + 0xc) * 32.0 - fStack_1e4 * 0.5;
  }
  uVar11 = FUN_14044f930();
  uStack_1f0 = CONCAT44(fVar36,fVar34);
  FUN_140450490(uVar11,&fStack_1f8,&uStack_1f0);
  fVar35 = fStack_1f4;
  if (*(int *)(param_1 + 0x18c) != 0) {
    lVar12 = FUN_14044f930();
    puVar17 = *(undefined8 **)(lVar12 + 0x28);
    puVar16 = *(undefined8 **)(lVar12 + 0x28);
    if (*(int *)(param_1 + 0x18c) == 1) {
      fVar36 = (float)FUN_140d0fa30(2000);
      uVar11 = FUN_14081d310();
      pppppppcStack_158 = (char *******)0x0;
      uStack_150 = 0;
      uStack_148 = 0;
      uStack_140 = 0;
      pppppppcStack_158 = (char *******)FUN_140041e90(0x20);
      uStack_148 = 0x18;
      uStack_140 = 0x1f;
      *pppppppcStack_158 = (char ******)0x7375622f656d6167;
      pppppppcStack_158[1] = (char ******)0x6974746168635f79;
      pppppppcStack_158[2] = (char ******)0x78657474722e676e;
      *(char *)(pppppppcStack_158 + 3) = '\0';
      plVar18 = (longlong *)FUN_140ce11a0(uVar11,&pppppppcStack_158,1);
      uStack_1f0 = 0;
      uStack_208 = 2;
      uStack_210 = 0;
      uStack_218 = 0;
      uStack_220 = 0;
      uStack_228 = uStack_228 & 0xffffff00;
      puStack_230 = &uStack_1f0;
      fStack_238 = 0.0;
      uStack_240 = CONCAT44(uStack_240._4_4_,0xffffff64);
      puStack_248 = (undefined8 *)((ulonglong)puStack_248 & 0xffffffffffffff00);
      pfStack_250 = (float *)&uStack_198;
      uStack_258 = uStack_258 & 0xffffffff00000000;
      uStack_198 = puVar17;
      (**(code **)(*plVar18 + 0x68))(plVar18,*(code **)(*plVar18 + 0x68),fVar36 + fVar36 + fVar35,0)
      ;
      FUN_140066150(&pppppppcStack_158);
    }
    else if (*(int *)(param_1 + 0x18c) == 2) {
      uVar11 = FUN_14081d310();
      pppppppcStack_158 = (char *******)0x0;
      uStack_150 = 0;
      uStack_148 = 0;
      uStack_140 = 0;
      pppppppcStack_158 = (char *******)FUN_140041e90(0x20);
      uStack_148 = 0x13;
      uStack_140 = 0x1f;
      *pppppppcStack_158 = (char ******)0x7375622f656d6167;
      pppppppcStack_158[1] = (char ******)0x74722e6272625f79;
      *(undefined2 *)(pppppppcStack_158 + 2) = 0x6574;
      *(char *)((longlong)pppppppcStack_158 + 0x12) = 'x';
      *(char *)((longlong)pppppppcStack_158 + 0x13) = '\0';
      plVar18 = (longlong *)FUN_140ce11a0(uVar11,&pppppppcStack_158,1);
      uStack_1f0 = 0;
      uStack_208 = 2;
      uStack_210 = 0;
      uStack_218 = 0;
      uStack_220 = 0;
      uStack_228 = uStack_228 & 0xffffff00;
      puStack_230 = &uStack_1f0;
      fStack_238 = 0.0;
      uStack_240 = CONCAT44(uStack_240._4_4_,0xffffff64);
      puStack_248 = (undefined8 *)((ulonglong)puStack_248 & 0xffffffffffffff00);
      pfStack_250 = (float *)&uStack_198;
      uStack_258 = uStack_258 & 0xffffffff00000000;
      uStack_198 = puVar16;
      (**(code **)(*plVar18 + 0x68))(plVar18,*(code **)(*plVar18 + 0x68),fVar35,0);
      if (0xf < uStack_140) {
        FUN_140241620(&pppppppcStack_158,pppppppcStack_158);
      }
    }
  }
  fStack_1f8 = fStack_1f8 - fStack_1e8 * 0.5;
  fStack_1f4 = fStack_1f4 - fStack_1e4 * 0.5;
  if (*(longlong *)(param_1 + 0x178) != 0) {
    fStack_1f8 = fStack_1f8 + fStack_1e4 * 0.5;
  }
  if ((*(byte *)(param_1 + 0x2a5) < 5) &&
     (lVar12 = FUN_14054de20(), *(char *)(lVar12 + 0x360) == '\0')) {
    *(undefined1 *)(param_1 + 0x2a5) = 0xff;
  }
  fVar35 = *(float *)(param_1 + 0x284);
  if ((fVar35 < 1.0) && (0.0 < fVar35)) {
    if (fVar35 <= 0.5) {
      iVar9 = (int)(fVar35 * 512.0);
      if (0xff < (int)(fVar35 * 512.0)) {
        iVar9 = 0xff;
      }
LAB_140507954:
      iVar10 = iVar9;
      iVar24 = 0xff;
    }
    else {
      iVar10 = 0xff;
      iVar24 = (int)((1.0 - fVar35) * 512.0);
      iVar9 = 0xff;
      if (0xff < iVar24) goto LAB_140507954;
    }
    uStack_1f0 = 0;
    puStack_248 = &uStack_1f0;
    pfStack_250 = (float *)((ulonglong)pfStack_250 & 0xffffffff00000000);
    uStack_258 = CONCAT44(uStack_258._4_4_,(iVar10 * 0x100 + iVar24) * 0x100 + 0xff);
    FUN_1404d21a0(puStack_248,0xff,fStack_1e8 * fVar35,fStack_1e4);
  }
  if ((*(longlong *)(param_1 + 0x128) == 0) &&
     (lVar12 = FUN_140394930(), 0x1a < *(int *)(lVar12 + 0xdc0))) {
    fVar35 = fStack_1e4 * 0.03125 * 1.2;
    uVar20 = uVar22;
    uVar21 = uVar22;
    do {
      lVar12 = FUN_14062b870(param_1 + 0x2f0,uVar20);
      uVar26 = (ulonglong)((int)uVar21 + 1);
      if (lVar12 == 0) {
        uVar26 = uVar21;
      }
      uVar8 = (int)uVar20 + 1;
      uVar20 = (ulonglong)uVar8;
      uVar21 = uVar26;
    } while ((int)uVar8 < 5);
    fVar28 = fStack_1d8;
    if (0 < (int)uVar26) {
      fVar36 = fStack_1f4 - fStack_1e4;
      lVar12 = param_1 + 0x2f0;
      lVar19 = FUN_14062b870(lVar12,0);
      if (lVar19 != 0) {
        uVar11 = FUN_14062b870(param_1 + 0x2f0,0);
        lVar19 = FUN_140694ed0(uVar11);
        uVar11 = FUN_14044dbd0();
        uVar13 = FUN_14062b870(lVar12,0);
        uVar6 = FUN_140696020(uVar13);
        uVar11 = FUN_14044da70(uVar11,uVar6,0);
        uStack_1f0 = 0;
        uStack_198 = (undefined8 *)CONCAT44(fVar35,fVar35);
        uStack_208 = 2;
        uStack_210 = 0;
        uStack_218 = 0;
        uStack_220 = 0;
        uStack_228 = uStack_228 & 0xffffff00;
        puStack_230 = &uStack_1f0;
        fStack_238 = 0.0;
        uStack_240 = CONCAT44(uStack_240._4_4_,0xffffffff);
        puStack_248 = (undefined8 *)CONCAT71(puStack_248._1_7_,1);
        pfStack_250 = (float *)&uStack_198;
        uStack_258 = CONCAT44(uStack_258._4_4_,(uint)*(byte *)(lVar19 + 0x61));
        FUN_140cce9b0(uVar11,pfStack_250,fVar36,*(undefined1 *)(lVar19 + 0x60));
      }
      lVar19 = FUN_14062b870(lVar12,1);
      if (lVar19 != 0) {
        uVar11 = FUN_14062b870(param_1 + 0x2f0,1);
        lVar19 = FUN_140694ed0(uVar11);
        uVar11 = FUN_14044dbd0();
        uVar13 = FUN_14062b870(lVar12,1);
        uVar6 = FUN_140696020(uVar13);
        uVar11 = FUN_14044da70(uVar11,uVar6,0);
        uStack_1f0 = 0;
        uStack_198 = (undefined8 *)CONCAT44(fVar35,fVar35);
        uStack_208 = 2;
        uStack_210 = 0;
        uStack_218 = 0;
        uStack_220 = 0;
        uStack_228 = uStack_228 & 0xffffff00;
        puStack_230 = &uStack_1f0;
        fStack_238 = 0.0;
        uStack_240 = CONCAT44(uStack_240._4_4_,0xffffffff);
        puStack_248 = (undefined8 *)CONCAT71(puStack_248._1_7_,1);
        pfStack_250 = (float *)&uStack_198;
        uStack_258 = CONCAT44(uStack_258._4_4_,(uint)*(byte *)(lVar19 + 0x61));
        FUN_140cce9b0(uVar11,pfStack_250,fVar36,*(undefined1 *)(lVar19 + 0x60));
      }
      lVar19 = FUN_14062b870(lVar12,2);
      if (lVar19 != 0) {
        uVar11 = FUN_14062b870(param_1 + 0x2f0,2);
        lVar19 = FUN_140694ed0(uVar11);
        uVar11 = FUN_14044dbd0();
        uVar13 = FUN_14062b870(lVar12,2);
        uVar6 = FUN_140696020(uVar13);
        uVar11 = FUN_14044da70(uVar11,uVar6,0);
        uStack_1f0 = 0;
        uStack_198 = (undefined8 *)CONCAT44(fVar35,fVar35);
        uStack_208 = 2;
        uStack_210 = 0;
        uStack_218 = 0;
        uStack_220 = 0;
        uStack_228 = uStack_228 & 0xffffff00;
        puStack_230 = &uStack_1f0;
        fStack_238 = 0.0;
        uStack_240 = CONCAT44(uStack_240._4_4_,0xffffffff);
        puStack_248 = (undefined8 *)CONCAT71(puStack_248._1_7_,1);
        pfStack_250 = (float *)&uStack_198;
        uStack_258 = CONCAT44(uStack_258._4_4_,(uint)*(byte *)(lVar19 + 0x61));
        FUN_140cce9b0(uVar11,pfStack_250,fVar36,*(undefined1 *)(lVar19 + 0x60));
      }
      lVar12 = FUN_14062b870(param_1 + 0x2f0,3);
      if (lVar12 != 0) {
        uVar11 = FUN_14062b870(param_1 + 0x2f0,3);
        lVar12 = FUN_140694ed0(uVar11);
        uVar11 = FUN_14044dbd0();
        uVar13 = FUN_14062b870(param_1 + 0x2f0,3);
        uVar6 = FUN_140696020(uVar13);
        uVar11 = FUN_14044da70(uVar11,uVar6,0);
        uStack_1f0 = 0;
        uStack_198 = (undefined8 *)CONCAT44(fVar35,fVar35);
        uStack_208 = 2;
        uStack_210 = 0;
        uStack_218 = 0;
        uStack_220 = 0;
        uStack_228 = uStack_228 & 0xffffff00;
        puStack_230 = &uStack_1f0;
        fStack_238 = 0.0;
        uStack_240 = CONCAT44(uStack_240._4_4_,0xffffffff);
        puStack_248 = (undefined8 *)CONCAT71(puStack_248._1_7_,1);
        pfStack_250 = (float *)&uStack_198;
        uStack_258 = CONCAT44(uStack_258._4_4_,(uint)*(byte *)(lVar12 + 0x61));
        FUN_140cce9b0(uVar11,pfStack_250,fVar36,*(undefined1 *)(lVar12 + 0x60));
      }
      lVar12 = FUN_14062b870(param_1 + 0x2f0,4);
      fVar28 = fStack_1d8;
      if (lVar12 != 0) {
        uVar11 = FUN_14062b870(param_1 + 0x2f0,4);
        lVar12 = FUN_140694ed0(uVar11);
        uVar11 = FUN_14044dbd0();
        uVar13 = FUN_14062b870(param_1 + 0x2f0,4);
        uVar6 = FUN_140696020(uVar13);
        uVar11 = FUN_14044da70(uVar11,uVar6,0);
        uStack_1f0 = 0;
        uStack_198 = (undefined8 *)CONCAT44(fVar35,fVar35);
        uStack_208 = 2;
        uStack_210 = 0;
        uStack_218 = 0;
        uStack_220 = 0;
        uStack_228 = uStack_228 & 0xffffff00;
        puStack_230 = &uStack_1f0;
        fStack_238 = 0.0;
        uStack_240 = CONCAT44(uStack_240._4_4_,0xffffffff);
        puStack_248 = (undefined8 *)CONCAT71(puStack_248._1_7_,1);
        pfStack_250 = (float *)&uStack_198;
        uStack_258 = CONCAT44(uStack_258._4_4_,(uint)*(byte *)(lVar12 + 0x61));
        FUN_140cce9b0(uVar11,pfStack_250,fVar36,*(undefined1 *)(lVar12 + 0x60));
        fVar28 = fStack_1d8;
      }
    }
  }
  uVar20 = uVar22;
  if (*(char *)(param_1 + 0x37b9) != '\0') {
    uVar20 = _DAT_141a5cae0;
    uVar21 = _DAT_141b139f8;
    if ((_DAT_141b139f8 == 0) &&
       (pcStack_138 = (char *)FUN_1411fdd20(0x6010), uVar20 = uVar22, uVar21 = uVar22,
       pcStack_138 != (char *)0x0)) {
      uVar20 = FUN_140a0a8b0(pcStack_138);
      uVar21 = uVar20;
    }
    _DAT_141b139f8 = uVar21;
    _DAT_141a5cae0 = uVar20;
    uVar20 = FUN_140a0aee0(_DAT_141b139f8,*(undefined4 *)(param_1 + 0x48));
  }
  if (bVar2) {
    if (uStack_168 < 4) goto LAB_140507ee7;
LAB_140507fdd:
    bVar31 = true;
  }
  else {
    if (((3 < uStack_168) && (uVar20 != 0)) && (*(char *)(uVar20 + 0x58) != '\0'))
    goto LAB_140507fdd;
LAB_140507ee7:
    bVar31 = false;
  }
  if ((*(int *)(*(longlong *)((longlong)ThreadLocalStoragePointer + (ulonglong)DAT_141ce4e80 * 8) +
               0x38) < DAT_141b14098) && (FUN_1411fe240(&DAT_141b14098), DAT_141b14098 == -1)) {
    FUN_140449940(&DAT_141b14010);
    FUN_1411fe180(&DAT_14150e300);
    FUN_1411fe1d4(&DAT_141b14098);
  }
  uStack_150 = 0;
  uStack_148 = 7;
  uStack_140 = 0xf;
  pppppppcStack_158 = (char *******)0x29617a7a697028;
  FUN_140cfc7a0(&DAT_141b14010,&uStack_f8,&pppppppcStack_158,0);
  lVar12 = FUN_1403949d0();
  FUN_1407a1f50(lVar12 + 0x358,&fStack_1c8,&uStack_f8,fVar33 + fVar33);
  if (*(char *)(param_1 + 0x3772) == '\0') {
    fVar35 = 1.0;
  }
  else {
    fVar35 = (float)FUN_140d0fa30(8000);
    fVar35 = ABS(fVar35) * 0.175 + 1.0;
  }
  if (*(char *)(param_1 + 0x3775) == '\0') {
    if (bVar31) {
      fVar35 = 1.0;
    }
  }
  else if (bVar31) {
    fVar35 = 1.0;
  }
  else {
    fVar35 = (float)FUN_140d0fa30(8000);
    fVar35 = ABS(fVar35) * 0.175 + 0.9;
  }
  if (*(char *)(param_1 + 0x3775) == '\0') {
    if (bVar31) {
      if (4 < *(byte *)(param_1 + 0x2a5)) {
        fVar32 = (float)FUN_140d0fa30(20000);
        fVar28 = (float)FUN_140d0fa30(12000);
        fVar36 = (float)FUN_140d0fa30(16000);
        pppppppcVar15 = (char *******)apppppppcStack_178;
        if (0xf < uStack_160) {
          pppppppcVar15 = apppppppcStack_178[0];
        }
        if (*(char *)((longlong)pppppppcVar15 + 1) == '9') {
          lVar12 = FUN_1403949d0();
          uStack_240 = 0;
          puStack_248 = (undefined8 *)0x0;
          pfStack_250 = (float *)CONCAT44(pfStack_250._4_4_,0x96);
          uStack_258 = CONCAT44(uStack_258._4_4_,fVar33);
          FUN_14079f870(lVar12 + 0x358,fStack_1f8 + 2.0,fStack_1f4 + 2.0,apppppppcStack_178);
        }
        else {
          lVar12 = FUN_1403949d0();
          uStack_240 = 0;
          puStack_248 = (undefined8 *)0x0;
          pfStack_250 = (float *)CONCAT44(pfStack_250._4_4_,0xffffffff);
          uStack_258 = CONCAT44(uStack_258._4_4_,fVar33);
          FUN_14079dcc0(lVar12 + 0x358,fStack_1f8 + 2.0,fStack_1f4 + 2.0,apppppppcStack_178);
        }
        lVar12 = FUN_1403949d0();
        lVar12 = lVar12 + 0x358;
        pfStack_250 = (float *)CONCAT44(pfStack_250._4_4_,
                                        (((int)(ABS(fVar32) * 127.0 + 128.0) * 0x100 +
                                         (int)(ABS(fVar28) * 127.0 + 128.0)) * 0x100 +
                                        (int)(ABS(fVar36) * 127.0 + 128.0)) * 0x100 + 0xff);
        goto LAB_140508519;
      }
      goto LAB_140508051;
    }
    if (*(char *)(param_1 + 0x3772) != '\0') {
      if (*(byte *)(param_1 + 0x2a5) < 5) goto LAB_140508051;
      fVar32 = (float)FUN_140d0fa30(8000);
      lVar12 = FUN_1403949d0();
      fVar32 = (ABS(fVar32) * 0.175 + 1.0) * fVar33;
      uStack_240 = 0;
      puStack_248 = (undefined8 *)0x0;
      pfStack_250._0_4_ = 0x86620396;
      uStack_258._0_4_ = fVar32;
      FUN_14079f870(lVar12 + 0x358,fStack_1f8 + 2.0,fStack_1f4 + 2.0,apppppppcStack_178);
      lVar12 = FUN_1403949d0();
      lVar12 = lVar12 + 0x358;
      pfStack_250 = (float *)CONCAT44(pfStack_250._4_4_,0xffff0096);
      uStack_258 = CONCAT44(uStack_258._4_4_,fVar32);
      goto LAB_140508520;
    }
    if (*(char *)(param_1 + 0x3773) != '\0') {
      if (*(byte *)(param_1 + 0x2a5) < 5) goto LAB_140508051;
      lVar12 = FUN_1403949d0();
      uStack_240 = 0;
      puStack_248 = (undefined8 *)0x0;
      pfStack_250._0_4_ = 0x6ff0f9c8;
      uStack_258 = CONCAT44(uStack_258._4_4_,fVar33);
      FUN_14079f870(lVar12 + 0x358,fStack_1f8 + 2.0,fStack_1f4 + 2.0,apppppppcStack_178);
      lVar12 = FUN_1403949d0();
      lVar12 = lVar12 + 0x358;
      pfStack_250 = (float *)CONCAT44(pfStack_250._4_4_,0x1e94f7ff);
      goto LAB_140508519;
    }
    if ((*(char *)(param_1 + 0x3774) != '\0') && (fVar28 == 0.0)) {
      if (*(byte *)(param_1 + 0x2a5) < 5) goto LAB_140508051;
      lVar12 = FUN_1403949d0();
      lVar12 = lVar12 + 0x358;
      pfStack_250 = (float *)CONCAT44(pfStack_250._4_4_,0xffff);
      goto LAB_140508519;
    }
    if (*(char *)(param_1 + 0x3778) == '\0') {
      lVar12 = FUN_140394930();
      if (0.2 <= *(float *)(lVar12 + 0xd80)) {
        lVar12 = FUN_1403949d0();
        uStack_240 = 0;
        puStack_248 = (undefined8 *)0x0;
        if (fVar28 == 0.0) {
          fVar28 = fStack_1f8 + 1.0;
          pfStack_250 = (float *)CONCAT44(pfStack_250._4_4_,0x96);
        }
        else {
          fVar28 = fStack_1f8 + 2.0;
          pfStack_250 = (float *)CONCAT44(pfStack_250._4_4_,0xff);
          fVar32 = 2.0;
        }
        uStack_258 = CONCAT44(uStack_258._4_4_,fVar33);
        FUN_14079f870(lVar12 + 0x358,fVar28,fStack_1f4 + fVar32,apppppppcStack_178);
      }
      if (4 < *(byte *)(param_1 + 0x2a5)) {
        lVar12 = FUN_1403949d0();
        uStack_240 = 0;
        puStack_248 = (undefined8 *)0x0;
        pfStack_250 = (float *)CONCAT44(pfStack_250._4_4_,0xffffffff);
        uStack_258 = CONCAT44(uStack_258._4_4_,fVar33);
        FUN_14079dcc0(lVar12 + 0x358);
        goto LAB_14050856d;
      }
      goto LAB_1405084f0;
    }
    if (*(byte *)(param_1 + 0x2a5) < 5) goto LAB_140508051;
    FUN_140d0fa30(8000);
    lVar12 = FUN_1403949d0();
    uStack_240 = 0;
    puStack_248 = (undefined8 *)0x0;
    pfStack_250 = (float *)CONCAT44(pfStack_250._4_4_,0x32);
    uStack_258._0_4_ = fVar33;
    FUN_14079f870(lVar12 + 0x358,fStack_1f8 + 2.0,fStack_1f4 + 2.0,apppppppcStack_178);
    lVar12 = FUN_1403949d0();
    puStack_248 = (undefined8 *)0x0;
    pfStack_250 = (float *)0x0;
    uStack_258 = CONCAT44(uStack_258._4_4_,fVar33);
    FUN_14079e350(lVar12 + 0x358);
  }
  else {
    if (4 < *(byte *)(param_1 + 0x2a5)) {
      if (bVar31) {
        fVar32 = 1.0;
      }
      else {
        fVar32 = (float)FUN_140d0fa30(8000);
        fVar32 = ABS(fVar32) * 0.175 + 0.9;
      }
      lVar12 = FUN_1403949d0();
      puStack_248 = (undefined8 *)0x0;
      pfStack_250 = (float *)0x0;
      uStack_258._0_4_ = fVar32 * fVar33;
      FUN_14079f210(lVar12 + 0x358);
      lVar12 = FUN_1403949d0();
      puStack_248 = (undefined8 *)0x0;
      pfStack_250 = (float *)0x0;
      uStack_258 = CONCAT44(uStack_258._4_4_,fVar32 * fVar33);
      FUN_14079f210(lVar12 + 0x358);
      goto LAB_14050856d;
    }
LAB_140508051:
    lVar12 = FUN_1403949d0();
    uStack_240 = 0;
    puStack_248 = (undefined8 *)0x0;
    pfStack_250 = (float *)CONCAT44(pfStack_250._4_4_,0x96);
    uStack_258 = CONCAT44(uStack_258._4_4_,fVar33);
    FUN_14079f870(lVar12 + 0x358,fStack_1f8 + 2.0,fStack_1f4 + 2.0,apppppppcStack_178);
LAB_1405084f0:
    lVar12 = FUN_1403949d0();
    uVar7 = FUN_140635d80(*(undefined1 *)(param_1 + 0x2a5));
    lVar12 = lVar12 + 0x358;
    pfStack_250 = (float *)CONCAT44(pfStack_250._4_4_,uVar7);
LAB_140508519:
    uStack_258 = CONCAT44(uStack_258._4_4_,fVar33);
LAB_140508520:
    uStack_240 = 0;
    puStack_248 = (undefined8 *)0x0;
    FUN_14079f870(lVar12);
  }
LAB_14050856d:
  if ((uVar20 != 0) && (*(longlong *)(uVar20 + 8) != 0)) {
    uStack_1f0 = CONCAT44(fStack_1c4 * 0.25 + fStack_1f4,
                          fStack_1f8 - fStack_1c8 * 0.9 * *(float *)(uVar20 + 0x54));
    if ((*(int *)(uVar20 + 0x50) == 0) || (*(int *)(uVar20 + 0x50) == 1)) {
      uVar21 = _DAT_141a5cae0;
      uVar26 = _DAT_141b139f8;
      if ((_DAT_141b139f8 == 0) &&
         (pcStack_138 = (char *)FUN_1411fdd20(0x6010), uVar21 = uVar22, uVar26 = uVar22,
         pcStack_138 != (char *)0x0)) {
        uVar21 = FUN_140a0a8b0(pcStack_138);
        uVar26 = uVar21;
      }
      _DAT_141b139f8 = uVar26;
      _DAT_141a5cae0 = uVar21;
      pfStack_250 = (float *)((ulonglong)pfStack_250 & 0xffffffffffffff00);
      uStack_258 = CONCAT44(uStack_258._4_4_,fVar35);
      FUN_140a0af50(_DAT_141b139f8,uVar20,&uStack_1f0,fVar33 * *(float *)(uVar20 + 0x54));
    }
    if ((*(int *)(uVar20 + 0x50) == 0) || (*(int *)(uVar20 + 0x50) == 2)) {
      uVar21 = _DAT_141a5cae0;
      uVar26 = _DAT_141b139f8;
      if ((_DAT_141b139f8 == 0) &&
         (pcStack_138 = (char *)FUN_1411fdd20(0x6010), uVar21 = uVar22, uVar26 = uVar22,
         pcStack_138 != (char *)0x0)) {
        uVar21 = FUN_140a0a8b0(pcStack_138);
        uVar26 = uVar21;
      }
      _DAT_141b139f8 = uVar26;
      _DAT_141a5cae0 = uVar21;
      uVar21 = _DAT_141b139f8;
      fVar32 = *(float *)(uVar20 + 0x54);
      fVar36 = fVar35 * fStack_1e8 + fStack_1f8;
      fVar28 = (float)FUN_140d0fb50();
      uStack_198 = (undefined8 *)CONCAT44(fStack_1c4 * 0.25 + fStack_1f4,fVar28 + fVar36);
      pfStack_250 = (float *)CONCAT71(pfStack_250._1_7_,1);
      uStack_258 = CONCAT44(uStack_258._4_4_,fVar35);
      FUN_140a0af50(uVar21,uVar20,&uStack_198,fVar33 * fVar32);
    }
    fVar32 = 1.25;
    if (*(int *)(uVar20 + 0x50) == 1) {
      fVar32 = 0.25;
    }
    else if (*(int *)(uVar20 + 0x50) == 2) {
      fVar32 = 0.9;
    }
    fStack_1f8 = fStack_1f8 + fStack_1c8 * *(float *)(uVar20 + 0x54) * fVar32;
  }
  lVar12 = FUN_14054de20();
  if (*(int *)(lVar12 + 0x2c8) == 0) {
LAB_140508b58:
    if (uVar20 != 0) {
LAB_140508b5d:
      if (*(longlong *)(uVar20 + 8) != 0) {
        fVar32 = 2.15;
        if (*(int *)(uVar20 + 0x50) == 1) {
          fVar32 = 1.3;
        }
        else if (*(int *)(uVar20 + 0x50) == 2) {
          fVar32 = 1.0;
        }
        fStack_1f8 = fStack_1f8 - fStack_1c8 * *(float *)(uVar20 + 0x54) * fVar32;
      }
    }
  }
  else {
    lVar12 = FUN_140661970();
    lVar19 = FUN_14054de20();
    iVar9 = *(int *)(lVar19 + 0x2c8);
    if ((-1 < iVar9) ||
       ((ulonglong)(longlong)iVar9 <
        (ulonglong)((*(longlong *)(lVar12 + 0x10) - *(longlong *)(lVar12 + 8)) / 0x838))) {
      uVar22 = (longlong)iVar9 * 0x838 + *(longlong *)(lVar12 + 8);
    }
    if (*(int *)(uVar22 + 4) != 1) goto LAB_140508b58;
    lVar12 = FUN_140394930();
    plVar18 = (longlong *)(lVar12 + 0xce8);
    uVar8 = 0;
    if ((uVar20 == 0) || (*(longlong **)(uVar20 + 0x28) == (longlong *)0x0)) {
      uVar7 = 0;
      if (plVar18 != (longlong *)0x0) goto LAB_1405087df;
    }
    else {
      uVar8 = *(uint *)(uVar20 + 0x30);
      plVar18 = *(longlong **)(uVar20 + 0x28);
      uVar7 = *(undefined4 *)(uVar20 + 0x24);
LAB_1405087df:
      uVar29 = uVar7;
      if ((*(short *)((longlong)plVar18 + 0x1a) == -1) && (plVar18[10] == 0)) {
        pcStack_138 = (char *)0x0;
        uStack_130 = 0;
        uStack_128 = 0;
        uStack_120 = 0;
        pcStack_138 = (char *)FUN_140041e90(0x20);
        uStack_128 = 0x1c;
        uStack_120 = 0x1f;
        builtin_strncpy(pcStack_138,"game/tile_grid_overlay.rttex",0x1d);
        Surface::LoadFile(plVar18,&pcStack_138,1);
        (**(code **)(*plVar18 + 0x58))(plVar18,0x20,0x20);
        FUN_140ccda00(plVar18,0);
      }
    }
    fVar32 = (float)FUN_140d0fa30(1000);
    iVar9 = (int)(longlong)(fVar32 * 60.0 + 190.0) + -0x100;
    fVar28 = fStack_1f8 + fStack_1e8;
    fVar32 = (float)FUN_140d0fb50();
    *(float *)(param_1 + 700) = fVar32 + fVar28;
    *(float *)(param_1 + 0x2c0) = fStack_1f4;
    fVar28 = fStack_1e4 * 0.03125 * 1.2;
    fVar32 = fStack_1f4;
    if (fStack_1d8 != 0.0) {
      fVar28 = fVar28 * 1.5;
      fVar32 = (float)FUN_140d0fb80();
      *(float *)(param_1 + 700) = *(float *)(param_1 + 700) - fVar32;
      fVar32 = (float)FUN_140d0fb80();
      fVar32 = *(float *)(param_1 + 0x2c0) - fVar32;
      *(float *)(param_1 + 0x2c0) = fVar32;
    }
    *(float *)(param_1 + 700) = fVar28 * 0.5 * *(float *)(plVar18 + 0xe) + *(float *)(param_1 + 700)
    ;
    *(float *)(param_1 + 0x2c0) = fVar28 * 0.5 * *(float *)((longlong)plVar18 + 0x74) + fVar32;
    uVar22 = _DAT_141a5cae0;
    uVar21 = _DAT_141b139f8;
    if (_DAT_141b139f8 == 0) {
      pcStack_138 = (char *)FUN_1411fdd20(0x6010);
      uVar22 = 0;
      uVar21 = 0;
      if (pcStack_138 != (char *)0x0) {
        uVar22 = FUN_140a0a8b0(pcStack_138);
        uVar21 = uVar22;
      }
    }
    _DAT_141b139f8 = uVar21;
    _DAT_141a5cae0 = uVar22;
    uVar22 = _DAT_141b139f8;
    *(float *)(_DAT_141b139f8 + 8) = fVar28;
    *(float *)(uVar22 + 0xc) = fVar28;
    if (fStack_1d8 == 0.0) {
      uStack_1f0 = 0;
      fStack_238 = 0.0;
    }
    else {
      fVar32 = (float)FUN_140d0fa30(1000);
      iVar9 = (int)(longlong)(fVar32 * 60.0 + 190.0);
      if (uVar8 == 0) {
        iVar9 = iVar9 + -0x7f008000;
      }
      else {
        iVar9 = iVar9 + (uVar8 & 0xff0000) + (uVar8 & 0xff00) + (uVar8 & 0xff000000);
      }
      uStack_1f0 = 0;
      fStack_238 = (float)FUN_140d0fa30(3000);
      fStack_238 = fStack_238 * 20.0;
    }
    puStack_230 = &uStack_1f0;
    uStack_208 = 2;
    uStack_210 = 0;
    uStack_218 = 0;
    uStack_220 = 0;
    uStack_228 = uStack_228 & 0xffffff00;
    uStack_240 = CONCAT44(uStack_240._4_4_,iVar9);
    puStack_248 = (undefined8 *)CONCAT71(puStack_248._1_7_,1);
    pfStack_250 = (float *)&uStack_198;
    uStack_258 = CONCAT44(uStack_258._4_4_,uVar29);
    uStack_198 = (undefined8 *)CONCAT44(fVar28,fVar28);
    FUN_140cce9b0(plVar18);
    if (uVar20 != 0) {
      lVar12 = *(longlong *)(uVar20 + 0x40);
      if (lVar12 != 0) {
        if ((fStack_1d8 == 0.0) || (*(char *)(uVar20 + 0x48) == '\0')) {
          uStack_1f0 = 0;
          fStack_238 = 0.0;
          uVar29 = *(undefined4 *)(uVar20 + 0x38);
        }
        else {
          uStack_1f0 = 0;
          uVar29 = *(undefined4 *)(uVar20 + 0x38);
          fStack_238 = (float)FUN_140d0fa30(3000);
          fStack_238 = fStack_238 * 20.0;
        }
        uStack_198 = (undefined8 *)CONCAT44(fVar28,fVar28);
        uStack_208 = 2;
        uStack_210 = 0;
        uStack_218 = 0;
        uStack_220 = 0;
        uStack_228 = uStack_228 & 0xffffff00;
        puStack_230 = &uStack_1f0;
        uStack_240 = CONCAT44(uStack_240._4_4_,0xffffffff);
        puStack_248 = (undefined8 *)CONCAT71(puStack_248._1_7_,1);
        pfStack_250 = (float *)&uStack_198;
        uStack_258 = CONCAT44(uStack_258._4_4_,uVar29);
        FUN_140cce9b0(lVar12);
      }
      goto LAB_140508b5d;
    }
  }
  fVar32 = fStack_1d8;
  if (*(int *)(param_1 + 0x298) == 0) {
LAB_140508f8d:
    if (((*(byte *)(param_1 + 0x2a5) < 5) || ((*(uint *)(param_1 + 400) >> 0x15 & 1) != 0)) ||
       ((*(uint *)(param_1 + 400) >> 0x16 & 1) != 0)) {
      uVar11 = FUN_14081d310();
      uVar13 = FUN_140394930();
      pcStack_1c0 = (char *)0x0;
      uStack_1b8 = 0;
      uStack_1b0 = 0;
      uStack_1a8 = 0;
      pcStack_1c0 = (char *)FUN_140041e90(0x30);
      uStack_1b0 = 0x20;
      uStack_1a8 = 0x2f;
      builtin_strncpy(pcStack_1c0,"interface/flags/game_icons.rttex",0x21);
      uVar13 = FUN_1403959f0(uVar13,auStack_118,&pcStack_1c0);
      plVar18 = (longlong *)FUN_140ce11a0(uVar11,uVar13,0);
      if (0xf < uStack_100) {
        if ((0xfff < uStack_100 + 1) &&
           (0x1f < (CONCAT71(auStack_118[0]._1_7_,(undefined1)auStack_118[0]) -
                   *(longlong *)(CONCAT71(auStack_118[0]._1_7_,(undefined1)auStack_118[0]) + -8)) -
                   8U)) {
          uStack_258 = 0;
                    /* WARNING: Subroutine does not return */
          FUN_141210df8(0,0,0,0);
        }
        thunk_FUN_14127bc10();
      }
      uStack_108 = 0;
      uStack_100 = 0xf;
      auStack_118[0]._0_1_ = 0;
      if (plVar18 == (longlong *)0x0) {
        FUN_140c39b70("Error loading team icons");
        goto LAB_140509b14;
      }
      (**(code **)(*plVar18 + 0x58))(plVar18,0x10,0x10);
      FUN_140ccda00(plVar18,0);
      fStack_1e8 = (float)FUN_140ccede0(plVar18);
      fStack_1e8 = fStack_1e4 * fStack_1e8;
      fVar32 = (float)FUN_140d0fb50();
      fStack_1f8 = fStack_1f8 - fVar32;
      uStack_1f0 = 0;
      uStack_198 = (undefined8 *)
                   CONCAT44(fStack_1e4 / *(float *)((longlong)plVar18 + 0x74),
                            fStack_1e8 / *(float *)(plVar18 + 0xe));
      uStack_208 = 2;
      puStack_230 = &uStack_1f0;
      uStack_210 = 0;
      uStack_218 = 0;
      uStack_220 = 0;
      uStack_228 = uStack_228 & 0xffffff00;
      fStack_238 = 0.0;
      pfStack_250 = (float *)&uStack_198;
      uStack_240 = CONCAT44(uStack_240._4_4_,0xffffffff);
      puStack_248 = (undefined8 *)CONCAT71(puStack_248._1_7_,3);
      uStack_258 = uStack_258 & 0xffffffff00000000;
      bVar3 = 5;
      if (*(byte *)(param_1 + 0x2a5) < 5) {
        bVar3 = *(byte *)(param_1 + 0x2a5);
      }
      (**(code **)(*plVar18 + 0x68))(plVar18,*(code **)(*plVar18 + 0x68),fStack_1f4,bVar3);
    }
    else if (((*(char *)(param_1 + 0x3771) == '\0') || (*(int *)(param_1 + 0x98) == 0)) ||
            (uVar8 = *(uint *)(param_1 + 0xa0), uVar8 == 0)) {
      lVar12 = *(longlong *)(param_1 + 0x178);
      if ((lVar12 != 0) &&
         ((*(short *)(lVar12 + 0x1a) != -1 || (*(longlong *)(lVar12 + 0x50) != 0)))) {
        fVar33 = (float)FUN_140ccede0();
        fVar28 = fStack_1e4;
        fVar35 = (float)FUN_140d0fb50();
        lVar12 = *(longlong *)(param_1 + 0x178);
        fVar36 = fVar28 / *(float *)(lVar12 + 0x74);
        fVar28 = (fVar33 * fVar28) / *(float *)(lVar12 + 0x70);
        fStack_1f8 = (fStack_1f8 - fVar35) - *(float *)(lVar12 + 0x70) * 0.5 * fVar28;
        fStack_1f4 = fStack_1f4 + *(float *)(lVar12 + 0x74) * 0.5 * fVar36;
        if (fVar32 != 0.0) {
          fVar28 = fVar28 * 1.25;
          fVar36 = fVar36 * 1.25;
        }
        if (*(char *)(param_1 + 0x3775) == '\0') {
          if ((*(char *)(param_1 + 0x3772) != '\0') || (*(char *)(param_1 + 0x3773) != '\0')) {
            fVar32 = (float)FUN_140d0fa30(8000);
            *(undefined4 *)(*(longlong *)(param_1 + 0x178) + 0x34) = 1;
            uStack_1f0 = CONCAT44(fVar36 + ABS(fVar32) * 0.3,fVar28 + ABS(fVar32) * 0.3);
            uStack_228 = 2;
            puStack_230 = (undefined8 *)((ulonglong)puStack_230 & 0xffffffffffffff00);
            fStack_238 = (float)((uint)fStack_238 & 0xffffff00);
            uStack_240 = 0;
            puStack_248 = (undefined8 *)((ulonglong)puStack_248 & 0xffffffff00000000);
            pfStack_250 = (float *)CONCAT44(pfStack_250._4_4_,0xffffffff);
            uStack_258 = CONCAT71(uStack_258._1_7_,1);
            FUN_140ccc230(*(undefined8 *)(param_1 + 0x178));
            *(undefined4 *)(*(longlong *)(param_1 + 0x178) + 0x34) = 2;
            if (*(char *)(param_1 + 0x3773) != '\0') {
              fVar32 = (float)FUN_140d0fa30(4000);
              fVar28 = fVar28 + fVar28 + ABS(fVar32) * 0.25;
              fVar36 = fVar36 + fVar36 + ABS(fVar32) * 0.25;
            }
          }
        }
        else {
          fVar32 = (float)FUN_140d0fa30(8000);
          fStack_1f8 = fStack_1f8 + -4.0;
          fVar33 = (float)FUN_140d0fa30(20000);
          fVar35 = (float)FUN_140d0fa30(12000);
          fVar34 = (float)FUN_140d0fa30(16000);
          *(undefined4 *)(*(longlong *)(param_1 + 0x178) + 0x34) = 1;
          uStack_1f0 = CONCAT44((fVar36 + ABS(fVar32) * 0.25) * 0.9,
                                (fVar28 + ABS(fVar32) * 0.25) * 0.9);
          uStack_228 = 2;
          puStack_230 = (undefined8 *)((ulonglong)puStack_230 & 0xffffffffffffff00);
          fStack_238 = (float)((uint)fStack_238 & 0xffffff00);
          uStack_240 = 0;
          puStack_248 = (undefined8 *)((ulonglong)puStack_248 & 0xffffffff00000000);
          pfStack_250 = (float *)CONCAT44(pfStack_250._4_4_,
                                          (((int)(ABS(fVar33) * 127.0 + 128.0) * 0x100 +
                                           (int)(ABS(fVar35) * 127.0 + 128.0)) * 0x100 +
                                          (int)(ABS(fVar34) * 127.0 + 128.0)) * 0x100 + 0xff);
          uStack_258 = CONCAT71(uStack_258._1_7_,1);
          FUN_140ccc230(*(undefined8 *)(param_1 + 0x178));
          *(undefined4 *)(*(longlong *)(param_1 + 0x178) + 0x34) = 2;
        }
        uStack_1f0 = CONCAT44(fVar36,fVar28);
        uStack_228 = 2;
        puStack_230 = (undefined8 *)((ulonglong)puStack_230 & 0xffffffffffffff00);
        fStack_238 = (float)((uint)fStack_238 & 0xffffff00);
        uStack_240 = 0;
        puStack_248 = (undefined8 *)((ulonglong)puStack_248 & 0xffffffff00000000);
        pfStack_250 = (float *)CONCAT44(pfStack_250._4_4_,0xffffffff);
        uStack_258 = CONCAT71(uStack_258._1_7_,1);
        FUN_140ccc230(*(undefined8 *)(param_1 + 0x178));
      }
    }
    else {
      uVar30 = (int)uVar8 >> 0x10;
      uVar11 = FUN_140661970();
      uVar11 = FUN_140661440(uVar11,uVar30);
      uVar13 = FUN_140661970();
      uVar13 = FUN_140661440(uVar13,(int)(short)uVar8);
      uVar23 = FUN_14044dbd0();
      lVar12 = FUN_14044da70(uVar23,uVar30 & 0xffff,1);
      uVar23 = FUN_14044dbd0();
      lVar19 = FUN_14044da70(uVar23,uVar8 & 0xffff,1);
      if ((lVar12 != 0) && (lVar19 != 0)) {
        fVar28 = (float)FUN_140ccede0(lVar12);
        fVar32 = fStack_1e4;
        fVar33 = (float)FUN_140d0fb50();
        fVar35 = (fVar32 / *(float *)(lVar12 + 0x74)) * 1.5;
        fVar28 = ((fVar28 * fVar32) / *(float *)(lVar12 + 0x70)) * 1.5;
        fStack_1f8 = (fStack_1f8 - fVar33) - fVar28 * *(float *)(lVar12 + 0x70);
        fStack_1f4 = fStack_1f4 - *(float *)(lVar12 + 0x74) * 0.25 * fVar35;
        uStack_1f0 = uStack_1f0 & 0xffffffff00000000;
        uStack_198 = (undefined8 *)((ulonglong)uStack_198 & 0xffffffff00000000);
        fVar32 = fVar28;
        if (uVar30 != 0) {
          fVar32 = fVar28 * 0.6;
          FUN_1404380c0(uVar11,&uStack_1f0,&uStack_198);
          pcStack_138 = (char *)CONCAT44(fStack_1f4,fStack_1f8);
          uStack_240 = uStack_240 & 0xffffffffffffff00;
          puStack_248 = (undefined8 *)((ulonglong)puStack_248 & 0xffffffff00000000);
          pfStack_250 = (float *)((ulonglong)pfStack_250 & 0xffffffff00000000);
          uStack_258 = CONCAT44(uStack_258._4_4_,0xffffffff);
          RenderGUIItem(uVar11,&pcStack_138,fVar28,0xffffffff);
          fStack_1f8 = (*(float *)(lVar12 + 0x70) * 0.5 * fVar28 + fStack_1f8) -
                       *(float *)(lVar19 + 0x70) * 0.5 * fVar32;
          fStack_1f4 = (*(float *)(lVar12 + 0x70) * 0.5 * fVar35 + fStack_1f4) -
                       fVar35 * 0.6 * *(float *)(lVar19 + 0x70) * 0.5;
        }
        FUN_1404380c0(uVar13,&uStack_1f0,&uStack_198);
        pcStack_138 = (char *)CONCAT44(fStack_1f4,fStack_1f8);
        uStack_240 = uStack_240 & 0xffffffffffffff00;
        puStack_248 = (undefined8 *)((ulonglong)puStack_248 & 0xffffffff00000000);
        pfStack_250 = (float *)((ulonglong)pfStack_250 & 0xffffffff00000000);
        uStack_258 = CONCAT44(uStack_258._4_4_,0xffffffff);
        RenderGUIItem(uVar13,&pcStack_138,fVar32,0xffffffff);
      }
    }
    if (*(int *)(param_1 + 0x377c) != 6) {
      uStack_190 = 0;
      uStack_188 = 0;
      uStack_180 = 0xf;
      uStack_198 = (undefined8 *)0x0;
      GetRoleIconFileName(*(int *)(param_1 + 0x377c),&uStack_198);
      uVar11 = FUN_14081d310();
      uVar13 = FUN_140394930();
      uVar22 = uStack_188;
      pppppppcStack_158 = (char *******)0x0;
      uStack_150 = 0;
      uStack_148 = 0;
      uStack_140 = 0;
      puVar16 = &uStack_198;
      if (0xf < uStack_180) {
        puVar16 = uStack_198;
      }
      if (0x7fffffffffffffff < uStack_188) {
                    /* WARNING: Subroutine does not return */
        FUN_1400661d0();
      }
      if (uStack_188 < 0x10) {
        uStack_148 = uStack_188;
        uStack_140 = 0xf;
        pppppppcStack_158 = (char *******)*puVar16;
        uStack_150 = puVar16[1];
      }
      else {
        uVar21 = uStack_188 | 0xf;
        uVar20 = 0x7fffffffffffffff;
        if ((uVar21 < 0x8000000000000000) && (uVar20 = uVar21, uVar21 < 0x16)) {
          uVar20 = 0x16;
        }
        pppppppcStack_158 = (char *******)FUN_140041e90(uVar20 + 1);
        uStack_148 = uVar22;
        uStack_140 = uVar20;
        FUN_14140db20(pppppppcStack_158,puVar16,uVar22 + 1);
      }
      uVar13 = FUN_1403959f0(uVar13,auStack_118,&pppppppcStack_158);
      lVar12 = FUN_140ce11a0(uVar11,uVar13,0);
      if (0xf < uStack_100) {
        if ((0xfff < uStack_100 + 1) &&
           (0x1f < (CONCAT71(auStack_118[0]._1_7_,(undefined1)auStack_118[0]) -
                   *(longlong *)(CONCAT71(auStack_118[0]._1_7_,(undefined1)auStack_118[0]) + -8)) -
                   8U)) {
          uStack_258 = 0;
                    /* WARNING: Subroutine does not return */
          FUN_141210df8(0,0,0,0);
        }
        thunk_FUN_14127bc10();
      }
      uStack_108 = 0;
      uStack_100 = 0xf;
      auStack_118[0]._0_1_ = 0;
      if (lVar12 != 0) {
        fVar32 = (float)FUN_140ccede0(lVar12);
        fVar28 = (float)FUN_140d0fb50();
        fVar33 = fStack_1e4 / *(float *)(lVar12 + 0x74);
        fVar32 = (fStack_1e4 * fVar32) / *(float *)(lVar12 + 0x70);
        fStack_1f8 = (fStack_1f8 - fVar28) - *(float *)(lVar12 + 0x70) * fVar32;
        if (fStack_1d8 != 0.0) {
          fVar32 = fVar32 * 1.25;
          fVar33 = fVar33 * 1.25;
          fStack_1f8 = fStack_1f8 - fVar28 * 1.25;
        }
        if ((*(char *)(param_1 + 0x3772) == '\0') && (*(char *)(param_1 + 0x3773) == '\0')) {
          if (*(char *)(param_1 + 0x3775) != '\0') {
            fVar28 = (float)FUN_140d0fa30(8000);
            fVar35 = (float)FUN_140d0fa30(20000);
            fVar36 = (float)FUN_140d0fa30(12000);
            fVar34 = (float)FUN_140d0fa30(16000);
            *(undefined4 *)(*(longlong *)(param_1 + 0x178) + 0x34) = 1;
            uStack_1f0 = CONCAT44(fVar33 + ABS(fVar28) * 0.25,fVar32 + ABS(fVar28) * 0.25);
            uStack_228 = 2;
            puStack_230 = (undefined8 *)((ulonglong)puStack_230 & 0xffffffffffffff00);
            fStack_238 = (float)((uint)fStack_238 & 0xffffff00);
            uStack_240 = 0;
            puStack_248 = (undefined8 *)((ulonglong)puStack_248 & 0xffffffff00000000);
            pfStack_250 = (float *)CONCAT44(pfStack_250._4_4_,
                                            (((int)(ABS(fVar35) * 127.0 + 128.0) * 0x100 +
                                             (int)(ABS(fVar36) * 127.0 + 128.0)) * 0x100 +
                                            (int)(ABS(fVar34) * 127.0 + 128.0)) * 0x100 + 0xff);
            uStack_258 = CONCAT71(uStack_258._1_7_,1);
            FUN_140ccc230(*(undefined8 *)(param_1 + 0x178));
            *(undefined4 *)(*(longlong *)(param_1 + 0x178) + 0x34) = 2;
          }
        }
        else {
          fVar28 = (float)FUN_140d0fa30(8000);
          *(undefined4 *)(lVar12 + 0x34) = 1;
          uStack_1f0 = CONCAT44(fVar33 + ABS(fVar28) * 0.3,fVar32 + ABS(fVar28) * 0.3);
          uStack_228 = 2;
          puStack_230 = (undefined8 *)((ulonglong)puStack_230 & 0xffffffffffffff00);
          fStack_238 = (float)((uint)fStack_238 & 0xffffff00);
          uStack_240 = 0;
          puStack_248 = (undefined8 *)((ulonglong)puStack_248 & 0xffffffff00000000);
          pfStack_250 = (float *)CONCAT44(pfStack_250._4_4_,0xffffffff);
          uStack_258 = CONCAT71(uStack_258._1_7_,1);
          FUN_140ccc230(lVar12);
          *(undefined4 *)(lVar12 + 0x34) = 2;
        }
        uStack_1f0 = CONCAT44(fVar33,fVar32);
        uStack_228 = 2;
        puStack_230 = (undefined8 *)((ulonglong)puStack_230 & 0xffffffffffffff00);
        fStack_238 = (float)((uint)fStack_238 & 0xffffff00);
        uStack_240 = 0;
        puStack_248 = (undefined8 *)((ulonglong)puStack_248 & 0xffffffff00000000);
        pfStack_250 = (float *)CONCAT44(pfStack_250._4_4_,0xffffffff);
        uStack_258 = CONCAT71(uStack_258._1_7_,1);
        FUN_140ccc230(lVar12);
      }
      if (0xf < uStack_180) {
        if ((0xfff < uStack_180 + 1) &&
           (0x1f < (ulonglong)((longlong)uStack_198 + (-8 - uStack_198[-1])))) {
          uStack_258 = 0;
                    /* WARNING: Subroutine does not return */
          FUN_141210df8(0,0,0,0);
        }
        goto LAB_140509b07;
      }
    }
  }
  else {
    uVar11 = FUN_140394930();
    pcStack_1c0 = (char *)0x0;
    uStack_1b8 = 0;
    uStack_1b0 = 0;
    uStack_1a8 = 0;
    pcStack_1c0 = (char *)FUN_140041e90(0x30);
    uStack_1b0 = 0x23;
    uStack_1a8 = 0x2f;
    builtin_strncpy(pcStack_1c0,"interface/flags/faction_icons.rttex",0x24);
    FUN_1403959f0(uVar11,auStack_118,&pcStack_1c0);
    uVar11 = FUN_14081d310();
    plVar18 = (longlong *)FUN_140ce11a0(uVar11,auStack_118,0);
    if ((plVar18 != (longlong *)0x0) &&
       ((*(short *)((longlong)plVar18 + 0x1a) != -1 || (plVar18[10] != 0)))) {
      (**(code **)(*plVar18 + 0x58))(plVar18,0x10,0x10);
      FUN_140ccda00(plVar18,0);
      fVar32 = fStack_1d8;
      FUN_140d0fb80();
      FUN_140d0fb50();
      fVar28 = (float)FUN_140d0fa30(1000);
      uStack_1f0 = 0;
      uVar8 = (uint)(0 < *(int *)(param_1 + 0x29c));
      if (*(int *)(param_1 + 0x29c) < 2) {
        uStack_198 = (undefined8 *)0x3fc000003fc00000;
        uStack_208 = 2;
        uStack_210 = 0;
        uStack_218 = 0;
        uStack_220 = 0;
        uStack_228 = uStack_228 & 0xffffff00;
        puStack_230 = &uStack_1f0;
        fStack_238 = 0.0;
        uStack_240 = CONCAT44(uStack_240._4_4_,0xffffffff);
        puStack_248 = (undefined8 *)CONCAT71(puStack_248._1_7_,1);
        pfStack_250 = (float *)&uStack_198;
        uStack_258 = CONCAT44(uStack_258._4_4_,uVar8);
        (**(code **)(*plVar18 + 0x68))(plVar18);
      }
      else {
        fStack_238 = (float)FUN_140d0fa30(3000);
        fStack_238 = fStack_238 * 20.0;
        uStack_198 = (undefined8 *)0x3fc000003fc00000;
        uStack_208 = 2;
        uStack_210 = 0;
        uStack_218 = 0;
        uStack_220 = 0;
        uStack_228 = uStack_228 & 0xffffff00;
        puStack_230 = &uStack_1f0;
        uStack_240 = CONCAT44(uStack_240._4_4_,(int)(longlong)(fVar28 * 60.0 + 190.0) + -0x100);
        puStack_248 = (undefined8 *)CONCAT71(puStack_248._1_7_,1);
        pfStack_250 = (float *)&uStack_198;
        uStack_258 = CONCAT44(uStack_258._4_4_,uVar8);
        FUN_140cce9b0(plVar18);
      }
      uVar29 = 0xff00ff;
      if (*(int *)(param_1 + 0x29c) < 2) {
        uVar29 = 0xffffffff;
      }
      if (0 < *(int *)(param_1 + 0x29c)) {
        FUN_14014f720(&pcStack_138,*(undefined4 *)(param_1 + 0x2a0));
        lVar12 = FUN_1403949d0();
        FUN_1407a1f50(lVar12 + 0x358,&uStack_1f0,&pcStack_138,fVar33);
        lVar12 = FUN_1403949d0();
        uStack_240 = 0;
        puStack_248 = (undefined8 *)0x0;
        pfStack_250 = (float *)CONCAT44(pfStack_250._4_4_,uVar29);
        uStack_258 = CONCAT44(uStack_258._4_4_,fVar33);
        FUN_14079f870(lVar12 + 0x358);
        if (0xf < uStack_120) {
          if ((0xfff < uStack_120 + 1) &&
             ((char *)0x1f < pcStack_138 + (-8 - *(longlong *)(pcStack_138 + -8)))) {
            uStack_258 = 0;
                    /* WARNING: Subroutine does not return */
            FUN_141210df8(0,0,0,0);
          }
          thunk_FUN_14127bc10();
        }
      }
      if (0xf < uStack_100) {
        if ((0xfff < uStack_100 + 1) &&
           (0x1f < (CONCAT71(auStack_118[0]._1_7_,(undefined1)auStack_118[0]) -
                   *(longlong *)(CONCAT71(auStack_118[0]._1_7_,(undefined1)auStack_118[0]) + -8)) -
                   8U)) goto LAB_140509c23;
        thunk_FUN_14127bc10();
      }
      goto LAB_140508f8d;
    }
    FUN_140c39b70("Error loading Faction icons");
    if (0xf < uStack_100) {
      if ((0xfff < uStack_100 + 1) &&
         (0x1f < (CONCAT71(auStack_118[0]._1_7_,(undefined1)auStack_118[0]) -
                 *(longlong *)(CONCAT71(auStack_118[0]._1_7_,(undefined1)auStack_118[0]) + -8)) - 8U
         )) {
LAB_140509c23:
        uStack_258 = 0;
                    /* WARNING: Subroutine does not return */
        FUN_141210df8(0,0,0,0);
      }
LAB_140509b07:
      thunk_FUN_14127bc10();
    }
  }
LAB_140509b14:
  if (0xf < uStack_e0) {
    if ((0xfff < uStack_e0 + 1) &&
       (0x1f < (CONCAT71(uStack_f7,uStack_f8) - *(longlong *)(CONCAT71(uStack_f7,uStack_f8) + -8)) -
               8U)) {
LAB_140509cf2:
      uStack_258 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141210df8(0,0,0,0);
    }
    thunk_FUN_14127bc10();
  }
  uStack_e8 = 0;
  uStack_e0 = 0xf;
  uStack_f8 = 0;
LAB_140509b6f:
  if (0xf < uStack_160) {
    if ((0xfff < uStack_160 + 1) &&
       ((char *)0x1f <
        (char *)((longlong)apppppppcStack_178[0] + (-8 - (longlong)apppppppcStack_178[0][-1])))) {
      uStack_258 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141210df8(0,0,0,0);
    }
    thunk_FUN_14127bc10();
  }
  return;
}

