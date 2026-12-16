
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Type propagation algorithm not settling */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141094470(longlong param_1,longlong *param_2)

{
  undefined1 uVar1;
  undefined4 uVar2;
  ulonglong uVar3;
  longlong lVar4;
  char cVar5;
  uint uVar6;
  int iVar7;
  undefined4 uVar8;
  undefined8 uVar9;
  longlong lVar10;
  undefined1 *puVar11;
  char *pcVar12;
  char *pcVar13;
  longlong *plVar14;
  longlong *******ppppppplVar15;
  longlong *plVar16;
  longlong *plVar17;
  longlong *plVar18;
  undefined8 *******pppppppuVar19;
  longlong lVar20;
  ulonglong uVar21;
  undefined1 auStack_328 [32];
  ulonglong uStack_308;
  undefined4 uStack_300;
  undefined8 *****pppppuStack_2f8;
  char acStack_2f0 [8];
  longlong *plStack_2e8;
  undefined8 uStack_2e0;
  longlong *plStack_2d8;
  longlong lStack_2d0;
  undefined8 *******pppppppuStack_2c8;
  undefined8 uStack_2c0;
  longlong lStack_2b8;
  ulonglong uStack_2b0;
  longlong *plStack_2a8;
  undefined8 *******pppppppuStack_2a0;
  undefined8 uStack_298;
  ulonglong uStack_290;
  undefined8 *******pppppppuStack_288;
  longlong lStack_280;
  longlong *******appppppplStack_278 [2];
  longlong lStack_268;
  ulonglong uStack_260;
  undefined1 auStack_258 [56];
  undefined8 uStack_220;
  longlong alStack_218 [7];
  longlong *plStack_1e0;
  undefined1 auStack_198 [24];
  undefined1 auStack_180 [88];
  longlong alStack_128 [7];
  longlong *plStack_f0;
  undefined1 auStack_a8 [24];
  undefined1 auStack_90 [88];
  ulonglong uStack_38;
  
  uStack_38 = DAT_142221bc0 ^ (ulonglong)auStack_328;
  lVar20 = 0;
  FUN_14083c5a0(acStack_2f0,0);
  uStack_220 = 0;
  if ((ulonglong)param_2[3] < 0x10) {
    pppppppuStack_2a0 = (undefined8 *******)(param_2[2] + (longlong)param_2);
    plStack_2a8 = param_2;
  }
  else {
    pppppppuStack_2a0 = (undefined8 *******)(*param_2 + param_2[2]);
    plStack_2a8 = (longlong *)*param_2;
  }
  uStack_308 = uStack_308 & 0xffffffffffffff00;
  uVar9 = FUN_140839d00(alStack_218,&plStack_2a8,auStack_258,0);
  cVar5 = FUN_140fb1e80(uVar9,&pppppuStack_2f8,1);
  FUN_14063c130(auStack_180);
  FUN_140847620(auStack_198);
  if (plStack_1e0 != (longlong *)0x0) {
    (**(code **)(*plStack_1e0 + 0x20))(plStack_1e0,plStack_1e0 != alStack_218);
  }
  if (cVar5 == '\0') {
    FUN_14083c5a0(&plStack_2a8,0);
    uStack_2e0 = &plStack_2d8;
    lStack_2d0 = 0;
    plStack_2d8._0_1_ = cVar5;
    FUN_14088ed80(&lStack_2d0,0);
    plStack_2d8._0_1_ = 3;
    lVar10 = FUN_14175de24(0x20);
    pppppppuStack_288 = (undefined8 *******)&pppppuStack_2f8;
    lStack_280 = lVar10;
    FUN_140614a80(lVar10,param_2);
    uStack_2c0 = 0;
    lStack_2b8 = 7;
    uStack_2b0 = 0xf;
    pppppppuStack_2c8 = (undefined8 *******)0x6a624f6e6f736a;
    lStack_2d0 = lVar10;
    puVar11 = (undefined1 *)FUN_140b97e40(&plStack_2a8,&pppppppuStack_2c8);
    uVar1 = *puVar11;
    *puVar11 = (char)plStack_2d8;
    plStack_2d8 = (longlong *)CONCAT71(plStack_2d8._1_7_,uVar1);
    lVar10 = *(longlong *)(puVar11 + 8);
    *(longlong *)(puVar11 + 8) = lStack_2d0;
    lStack_2d0 = lVar10;
    FUN_14088ed80(&lStack_2d0,uVar1);
    uStack_300 = 0;
    uStack_308 = uStack_308 & 0xffffffffffffff00;
    plStack_2d8 = (longlong *)FUN_140b53430(&plStack_2a8,&pppppppuStack_2c8,0xffffffff,0x20);
    uStack_220 = 0;
    if ((ulonglong)plStack_2d8[3] < 0x10) {
      lStack_2d0 = plStack_2d8[2] + (longlong)plStack_2d8;
    }
    else {
      lStack_2d0 = plStack_2d8[2] + *plStack_2d8;
      plStack_2d8 = (longlong *)*plStack_2d8;
    }
    uStack_308 = uStack_308 & 0xffffffffffffff00;
    uVar9 = FUN_140839d00(alStack_128,&plStack_2d8,auStack_258,0);
    cVar5 = FUN_140fb1e80(uVar9,&pppppuStack_2f8,1);
    FUN_14063c130(auStack_90);
    FUN_140847620(auStack_a8);
    if (plStack_f0 != (longlong *)0x0) {
      (**(code **)(*plStack_f0 + 0x20))(plStack_f0,plStack_f0 != alStack_128);
    }
    if (0xf < uStack_2b0) {
      if ((0xfff < uStack_2b0 + 1) &&
         (0x1f < (ulonglong)((longlong)pppppppuStack_2c8 + (-8 - (longlong)pppppppuStack_2c8[-1]))))
      {
        uStack_308 = 0;
                    /* WARNING: Subroutine does not return */
        FUN_141770bb8(0,0,0,0);
      }
      thunk_FUN_1417db760();
    }
    if (cVar5 != '\0') {
      FUN_14088ed80(&pppppppuStack_2a0,(ulonglong)plStack_2a8 & 0xff);
      FUN_14088ed80(&plStack_2e8,acStack_2f0[0]);
      return;
    }
    FUN_1411a6480(&DAT_141d6a098);
    FUN_140d3cba0(&UNK_141d6a0d0);
    pppppppuStack_2c8 = (undefined8 *******)0x0;
    uStack_2c0 = 0;
    lStack_2b8 = 0;
    uStack_2b0 = 0;
    pppppppuStack_2c8 = (undefined8 *******)FUN_140607280(0x30);
    lStack_2b8 = 0x2c;
    uStack_2b0 = 0x2f;
    *pppppppuStack_2c8 = (undefined8 ******)0x6c69616620746f47;
    pppppppuStack_2c8[1] = (undefined8 ******)0x73726170206f7420;
    pppppppuStack_2c8[2] = (undefined8 ******)0x6576726573202065;
    pppppppuStack_2c8[3] = (undefined8 ******)0x6e6f707365722072;
    pppppppuStack_2c8[4] = (undefined8 ******)0x6c20726f66206573;
    *(undefined4 *)(pppppppuStack_2c8 + 5) = 0x6e69676f;
    *(undefined1 *)((longlong)pppppppuStack_2c8 + 0x2c) = 0;
    FUN_141078460(0,1,&pppppppuStack_2c8);
    if (0xf < uStack_2b0) {
      if ((0xfff < uStack_2b0 + 1) &&
         (0x1f < (ulonglong)((longlong)pppppppuStack_2c8 + (-8 - (longlong)pppppppuStack_2c8[-1]))))
      {
        uStack_308 = 0;
                    /* WARNING: Subroutine does not return */
        FUN_141770bb8(0,0,0,0);
      }
      thunk_FUN_1417db760();
    }
    lVar10 = _DAT_142215150;
    lVar4 = DAT_14242a870;
    if ((DAT_14242a870 == 0) &&
       (pppppppuStack_288 = (undefined8 *******)FUN_14175de24(0x18), lVar10 = lVar20, lVar4 = lVar20
       , pppppppuStack_288 != (undefined8 *******)0x0)) {
      lVar10 = FUN_140d92ee0(pppppppuStack_288);
      lVar4 = lVar10;
    }
    DAT_14242a870 = lVar4;
    _DAT_142215150 = lVar10;
    FUN_140d937c0(DAT_14242a870);
    FUN_14088ed80(&pppppppuStack_2a0,(ulonglong)plStack_2a8 & 0xff);
    FUN_14088ed80(&plStack_2e8,acStack_2f0[0]);
    return;
  }
  lVar10 = _DAT_142215150;
  lVar4 = DAT_14242a870;
  if ((DAT_14242a870 == 0) &&
     (pppppppuStack_288 = (undefined8 *******)FUN_14175de24(0x18), lVar10 = lVar20, lVar4 = lVar20,
     pppppppuStack_288 != (undefined8 *******)0x0)) {
    lVar10 = FUN_140d92ee0(pppppppuStack_288);
    lVar4 = lVar10;
  }
  DAT_14242a870 = lVar4;
  _DAT_142215150 = lVar10;
  FUN_140d937c0(DAT_14242a870);
  uStack_220 = 0;
  uStack_308 = uStack_308 & 0xffffffffffffff00;
  pcVar12 = (char *)FUN_140839ae0(&plStack_2a8,param_2,auStack_258,1);
  cVar5 = *pcVar12;
  *pcVar12 = acStack_2f0[0];
  pcVar13 = pcVar12 + 8;
  plVar14 = *(longlong **)pcVar13;
  *(longlong **)pcVar13 = plStack_2e8;
  acStack_2f0[0] = cVar5;
  plStack_2e8 = plVar14;
  FUN_14088ed80(pcVar13,*pcVar12);
  plVar14 = plStack_2e8;
  if (acStack_2f0[0] == '\x01') {
    plVar18 = (longlong *)((longlong *)*plStack_2e8)[1];
    cVar5 = *(char *)((longlong)plVar18 + 0x19);
    plVar16 = (longlong *)*plStack_2e8;
    while (cVar5 == '\0') {
      uVar3 = plVar18[6];
      plVar17 = plVar18 + 4;
      if (0xf < (ulonglong)plVar18[7]) {
        plVar17 = (longlong *)*plVar17;
      }
      uVar21 = uVar3;
      if (6 < uVar3) {
        uVar21 = 6;
      }
      uVar6 = FUN_14196d6f0(plVar17,&DAT_141d67988,uVar21);
      if (uVar6 == 0) {
        if (uVar3 < 6) {
          uVar6 = 0xffffffff;
        }
        else {
          uVar6 = (uint)(6 < uVar3);
        }
      }
      plVar17 = plVar18;
      if ((int)uVar6 < 0) {
        plVar18 = plVar18 + 2;
        plVar17 = plVar16;
      }
      plVar18 = (longlong *)*plVar18;
      plVar16 = plVar17;
      cVar5 = *(char *)((longlong)plVar18 + 0x19);
    }
    if (*(char *)((longlong)plVar16 + 0x19) == '\0') {
      plVar18 = plVar16 + 4;
      uVar3 = plVar16[6];
      if (0xf < (ulonglong)plVar16[7]) {
        plVar18 = (longlong *)*plVar18;
      }
      uVar21 = uVar3;
      if (6 < uVar3) {
        uVar21 = 6;
      }
      iVar7 = FUN_14196d6f0(plVar18,&DAT_141d67988,uVar21);
      if (iVar7 == 0) {
        if (6 < uVar3) goto LAB_141092a98;
      }
      else if (0 < iVar7) goto LAB_141092a98;
      plVar18 = (longlong *)*plVar14;
      if (plVar16 != plVar18) {
        plVar16 = (longlong *)plVar18[1];
        cVar5 = *(char *)((longlong)plVar16 + 0x19);
        while (cVar5 == '\0') {
          uVar3 = plVar16[6];
          plVar17 = plVar16 + 4;
          if (0xf < (ulonglong)plVar16[7]) {
            plVar17 = (longlong *)*plVar17;
          }
          uVar21 = uVar3;
          if (5 < uVar3) {
            uVar21 = 5;
          }
          uVar6 = FUN_14196d6f0(plVar17,&DAT_141d6a138,uVar21);
          if (uVar6 == 0) {
            if (uVar3 < 5) {
              uVar6 = 0xffffffff;
            }
            else {
              uVar6 = (uint)(5 < uVar3);
            }
          }
          plVar17 = plVar16;
          if ((int)uVar6 < 0) {
            plVar16 = plVar16 + 2;
            plVar17 = plVar18;
          }
          plVar16 = (longlong *)*plVar16;
          plVar18 = plVar17;
          cVar5 = *(char *)((longlong)plVar16 + 0x19);
        }
        if (*(char *)((longlong)plVar18 + 0x19) == '\0') {
          plVar16 = plVar18 + 4;
          uVar3 = plVar18[6];
          if (0xf < (ulonglong)plVar18[7]) {
            plVar16 = (longlong *)*plVar16;
          }
          uVar21 = uVar3;
          if (5 < uVar3) {
            uVar21 = 5;
          }
          iVar7 = FUN_14196d6f0(plVar16,&DAT_141d6a138,uVar21);
          if (iVar7 == 0) {
            if (5 < uVar3) goto LAB_141092a98;
          }
          else if (0 < iVar7) goto LAB_141092a98;
          if (plVar18 != (longlong *)*plVar14) {
            uStack_2c0 = 0;
            lStack_2b8 = 6;
            uStack_2b0 = 0xf;
            pppppppuStack_2c8 = (undefined8 *******)0x737574617473;
            pcVar13 = (char *)FUN_140b97e40(acStack_2f0,&pppppppuStack_2c8);
            if (*pcVar13 == '\x03') {
              uStack_2c0 = 0;
              lStack_2b8 = 5;
              uStack_2b0 = 0xf;
              pppppppuStack_2c8 = (undefined8 *******)0x6e656b6f74;
              pcVar13 = (char *)FUN_140b97e40(acStack_2f0,&pppppppuStack_2c8);
              if (*pcVar13 == '\x03') {
                uStack_2c0 = 0;
                lStack_2b8 = 6;
                uStack_2b0 = 0xf;
                pppppppuStack_2c8 = (undefined8 *******)0x737574617473;
                uVar9 = FUN_140b97e40(acStack_2f0,&pppppppuStack_2c8);
                FUN_140837980(uVar9,appppppplStack_278);
                plVar14 = plStack_2e8;
                ppppppplVar15 = (longlong *******)appppppplStack_278;
                if (0xf < uStack_260) {
                  ppppppplVar15 = appppppplStack_278[0];
                }
                if ((((lStack_268 == 7) && (*(int *)ppppppplVar15 == 0x63637573)) &&
                    (*(short *)((longlong)ppppppplVar15 + 4) == 0x7365)) &&
                   (*(char *)((longlong)ppppppplVar15 + 6) == 's')) {
                  uStack_2e0 = (longlong **)((ulonglong)uStack_2e0._4_4_ << 0x20);
                  plVar14 = (longlong *)FUN_140970620(0x14242cf10,&plStack_2a8,&uStack_2e0);
                  uVar9 = FUN_141091380(acStack_2f0,auStack_258,&UNK_141d6a170,*plVar14 + 0x18);
                  plVar14 = (longlong *)FUN_14096fb50(0x14242cf50,&plStack_2a8,uVar9);
                  uVar2 = *(undefined4 *)(*plVar14 + 0x30);
                  FUN_14063c130(auStack_258);
                  uStack_2e0 = (longlong **)CONCAT44(uStack_2e0._4_4_,2);
                  lStack_2b8 = 10;
                  uStack_2b0 = 0xf;
                  pppppppuStack_2c8 = (undefined8 *******)0x41746e756f636361;
                  uStack_2c0 = 0x6567;
                  uVar8 = FUN_141091460(acStack_2f0,&pppppppuStack_2c8,&uStack_2e0);
                  lVar20 = *(longlong *)(param_1 + 8);
                  uStack_2c0 = 0;
                  lStack_2b8 = 5;
                  uStack_2b0 = 0xf;
                  pppppppuStack_2c8 = (undefined8 *******)0x6e656b6f74;
                  uVar9 = FUN_140b97e40(acStack_2f0,&pppppppuStack_2c8);
                  uVar9 = FUN_140837980(uVar9,auStack_258);
                  FUN_1410938b0(*(undefined8 *)(lVar20 + 0x18),uVar9,uVar2,uVar8);
                  FUN_14063c130(auStack_258);
                }
                else {
                  ppppppplVar15 = (longlong *******)appppppplStack_278;
                  if (0xf < uStack_260) {
                    ppppppplVar15 = appppppplStack_278[0];
                  }
                  if (((lStack_268 == 5) && (*(int *)ppppppplVar15 == 0x736f6c63)) &&
                     (*(char *)((longlong)ppppppplVar15 + 4) == 'e')) {
                    FUN_140d3cba0(&UNK_141d68688);
                  }
                  else {
                    ppppppplVar15 = (longlong *******)appppppplStack_278;
                    if (0xf < uStack_260) {
                      ppppppplVar15 = appppppplStack_278[0];
                    }
                    if ((lStack_268 == 8) && (*ppppppplVar15 == (longlong ******)0x64656b6e696c6e75)
                       ) {
                      uStack_2e0 = (longlong **)((ulonglong)uStack_2e0._4_4_ << 0x20);
                      plVar14 = (longlong *)FUN_140970620(0x14242cf10,&plStack_2a8,&uStack_2e0);
                      uVar9 = FUN_141091380(acStack_2f0,auStack_258,&UNK_141d6a170,*plVar14 + 0x18);
                      plVar14 = (longlong *)FUN_14096fb50(0x14242cf50,&plStack_2a8,uVar9);
                      uVar2 = *(undefined4 *)(*plVar14 + 0x30);
                      FUN_14063c130(auStack_258);
                      FUN_141093c10(*(undefined8 *)(*(longlong *)(param_1 + 8) + 0x58),uVar2);
                    }
                    else {
                      ppppppplVar15 = (longlong *******)appppppplStack_278;
                      if (0xf < uStack_260) {
                        ppppppplVar15 = appppppplStack_278[0];
                      }
                      if (lStack_268 == 6) {
                        iVar7 = *(int *)ppppppplVar15 + -0x6c696166;
                        if (iVar7 == 0) {
                          iVar7 = *(ushort *)((longlong)ppppppplVar15 + 4) - 0x6465;
                        }
                        if (iVar7 == 0) {
                          if (acStack_2f0[0] == '\x01') {
                            plVar18 = (longlong *)((longlong *)*plStack_2e8)[1];
                            cVar5 = *(char *)((longlong)plVar18 + 0x19);
                            plVar16 = (longlong *)*plStack_2e8;
                            while (cVar5 == '\0') {
                              plVar17 = plVar18 + 4;
                              if (0xf < (ulonglong)plVar18[7]) {
                                plVar17 = (longlong *)*plVar17;
                              }
                              iVar7 = FUN_140b1a8b0(plVar17,plVar18[6],&DAT_141d6a1a8,7);
                              plVar17 = plVar18;
                              if (iVar7 < 0) {
                                plVar18 = plVar18 + 2;
                                plVar17 = plVar16;
                              }
                              plVar18 = (longlong *)*plVar18;
                              plVar16 = plVar17;
                              cVar5 = *(char *)((longlong)plVar18 + 0x19);
                            }
                            if (*(char *)((longlong)plVar16 + 0x19) == '\0') {
                              plVar18 = plVar16 + 4;
                              if (0xf < (ulonglong)plVar16[7]) {
                                plVar18 = (longlong *)*plVar18;
                              }
                              iVar7 = FUN_140b1a8b0(plVar18,plVar16[6],&DAT_141d6a1a8,7);
                              if ((iVar7 < 1) && (plVar16 != (longlong *)*plVar14)) {
                                pppppppuStack_2a0 = (undefined8 *******)0x0;
                                uStack_298 = 7;
                                uStack_290 = 0xf;
                                plStack_2a8 = (longlong *)0x6567617373656d;
                                uVar9 = FUN_140b97e40(acStack_2f0,&plStack_2a8);
                                FUN_140837980(uVar9,&pppppppuStack_2c8);
                                if (lStack_2b8 != 0) {
                                  pppppppuVar19 = &pppppppuStack_2c8;
                                  if (0xf < uStack_2b0) {
                                    pppppppuVar19 = pppppppuStack_2c8;
                                  }
                                  FUN_140d3cba0(&UNK_141d6a1cc,pppppppuVar19);
                                }
                                pppppppuStack_288 = &pppppppuStack_2c8;
                                if (0xf < uStack_2b0) {
                                  pppppppuStack_288 = pppppppuStack_2c8;
                                }
                                lStack_280 = lStack_2b8;
                                plStack_2a8 = (longlong *)0xd;
                                pppppppuStack_2a0 = &pppppppuStack_288;
                                plStack_2d8 = (longlong *)&UNK_141d6a1d8;
                                lStack_2d0 = 0x2c;
                                FUN_14128e690(auStack_258,&plStack_2d8,&plStack_2a8);
                                FUN_141078460(0,1,auStack_258);
                                FUN_14063c130(auStack_258);
                                FUN_14063c130(&pppppppuStack_2c8);
                                goto LAB_141093244;
                              }
                            }
                          }
                          plStack_2a8 = (longlong *)0x0;
                          pppppppuStack_2a0 = (undefined8 *******)0x0;
                          uStack_298 = 0;
                          uStack_290 = 0;
                          plStack_2a8 = (longlong *)FUN_140607280(0x20);
                          uStack_298 = 0x1b;
                          uStack_290 = 0x1f;
                          *plStack_2a8 = 0x6c69616620746f47;
                          plStack_2a8[1] = 0x7574617473206465;
                          plStack_2a8[2] = 0x6f6c20726f662073;
                          *(undefined2 *)(plStack_2a8 + 3) = 0x6967;
                          *(undefined1 *)((longlong)plStack_2a8 + 0x1a) = 0x6e;
                          *(undefined1 *)((longlong)plStack_2a8 + 0x1b) = 0;
                          FUN_141078460(0,1,&plStack_2a8);
                          if (0xf < uStack_290) {
                            FUN_140635e20(&plStack_2a8,plStack_2a8);
                          }
                          FUN_14063c130(appppppplStack_278);
                          FUN_14088ed80(&plStack_2e8,acStack_2f0[0]);
                          return;
                        }
                      }
                      pppppppuStack_2c8 = (undefined8 *******)0x0;
                      uStack_2c0 = 0;
                      lStack_2b8 = 0;
                      uStack_2b0 = 0;
                      pppppppuStack_2c8 = (undefined8 *******)FUN_140607280(0x20);
                      lStack_2b8 = 0x12;
                      uStack_2b0 = 0x1f;
                      *pppppppuStack_2c8 = (undefined8 ******)0x6e6b6e7520746547;
                      pppppppuStack_2c8[1] = (undefined8 ******)0x74617473206e776f;
                      *(undefined2 *)(pppppppuStack_2c8 + 2) = 0x7375;
                      *(undefined1 *)((longlong)pppppppuStack_2c8 + 0x12) = 0;
                      FUN_141078460(0,1,&pppppppuStack_2c8);
                      if (0xf < uStack_2b0) {
                        FUN_140635e20(&pppppppuStack_2c8,pppppppuStack_2c8);
                      }
                      FUN_1411a6480(&UNK_141d6a220);
                      FUN_140d3cba0(&UNK_141d6a240);
                    }
                  }
                }
LAB_141093244:
                FUN_14063c130(appppppplStack_278);
                FUN_14088ed80(&plStack_2e8,acStack_2f0[0]);
                return;
              }
            }
          }
        }
      }
    }
  }
LAB_141092a98:
  FUN_1411a6480(&DAT_141d6a140);
  FUN_140d3cba0(&UNK_141d6a0d0);
  pppppppuStack_2c8 = (undefined8 *******)0x0;
  uStack_2c0 = 0;
  lStack_2b8 = 0;
  uStack_2b0 = 0;
  pppppppuStack_2c8 = (undefined8 *******)FUN_140607280(0x30);
  lStack_2b8 = 0x29;
  uStack_2b0 = 0x2f;
  *pppppppuStack_2c8 = (undefined8 ******)0x6d20666f20656e4f;
  pppppppuStack_2c8[1] = (undefined8 ******)0x79726f7461646e61;
  pppppppuStack_2c8[2] = (undefined8 ******)0x6d20646c65696620;
  pppppppuStack_2c8[3] = (undefined8 ******)0x6e69206465737369;
  pppppppuStack_2c8[4] = (undefined8 ******)0x736e6f7073657220;
  *(undefined1 *)(pppppppuStack_2c8 + 5) = 0x65;
  *(undefined1 *)((longlong)pppppppuStack_2c8 + 0x29) = 0;
  FUN_141078460(0,1,&pppppppuStack_2c8);
  if (0xf < uStack_2b0) {
    if ((0xfff < uStack_2b0 + 1) &&
       (0x1f < (ulonglong)((longlong)pppppppuStack_2c8 + (-8 - (longlong)pppppppuStack_2c8[-1])))) {
      uStack_308 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  FUN_14088ed80(&plStack_2e8,acStack_2f0[0]);
  return;
}

