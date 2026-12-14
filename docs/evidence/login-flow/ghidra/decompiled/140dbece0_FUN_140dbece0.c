// function: FUN_140dbece0 @ 140dbece0
// callers:
// STRING 140727d00 = H.\$.H.|$ UH.l$.H..@.
// STRING 14078c5d0 = H.\$.VWAUAVAWH..0L.y.I..L.q.I..I+.L..H..L;.w)K...H.A.H..I...v.H..I...H.........3
// STRING 140c2d110 = H.\$.H.|$ AVH..0M..I..L.A.H..L;....
// STRING 140dbee4b = H.T$`H...v2H..H.L$HH..H..
// STRING 140dbee88 = f.o5...
// STRING 140dbeed6 = L.s.M.f.H.........H..I+.H.......
// STRING 140dbef02 = .W...D$H.W....L$XM.|$...
// STRING 140dbef3d = H;.H.B.H.K..3...H..H.D$HL.|$XH.\$`H.....
// STRING 140dbef44 = H.K..3...H..H.D$HL.|$XH.\$`H.....
// STRING 140dbef55 = L.|$XH.\$`H.....
// STRING 140dbf953 = H.|$ E3.E3.3.3..Q..
// STRING 140dbf968 = H.|$ E3.E3.3.3..<..
// STRING 140dbf97d = H.|$ E3.E3.3.3..'..
// STRING 140dbf992 = ......L.t$ E3.E3.3.3.....
// STRING 142221bc0 = .d)]R.

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_140dbece0(undefined8 *****param_1,undefined8 *param_2)

{
  undefined8 ****ppppuVar1;
  char *pcVar2;
  ulonglong uVar3;
  longlong lVar4;
  undefined1 uVar5;
  undefined4 uVar6;
  undefined8 uVar7;
  ulonglong *puVar8;
  longlong *plVar9;
  undefined8 *****pppppuVar10;
  undefined8 uVar11;
  undefined8 *****pppppuVar12;
  int *piVar13;
  undefined8 ****ppppuVar14;
  ulonglong uVar15;
  ulonglong uVar16;
  char *pcVar17;
  char *pcVar18;
  uint uVar19;
  longlong unaff_GS_OFFSET;
  undefined1 auStack_1b8 [13];
  char acStack_1ab [19];
  undefined8 uStack_198;
  uint uStack_188;
  undefined1 uStack_184;
  undefined8 ****ppppuStack_180;
  undefined8 *puStack_178;
  undefined8 ****ppppuStack_170;
  ulonglong uStack_168;
  char *pcStack_160;
  ulonglong uStack_158;
  undefined8 ****ppppuStack_150;
  ulonglong uStack_148;
  char *pcStack_140;
  ulonglong uStack_138;
  undefined8 ****ppppuStack_130;
  longlong lStack_128;
  longlong lStack_120;
  ulonglong uStack_118;
  ulonglong uStack_110;
  ulonglong uStack_108;
  char *pcStack_100;
  ulonglong uStack_f8;
  undefined8 ****ppppuStack_f0;
  longlong lStack_e8;
  char *pcStack_e0;
  ulonglong uStack_d8;
  undefined8 ****ppppuStack_d0;
  longlong lStack_c8;
  char *pcStack_c0;
  ulonglong uStack_b8;
  longlong lStack_b0;
  longlong lStack_a8;
  longlong lStack_a0;
  ulonglong uStack_98;
  longlong alStack_90 [3];
  ulonglong uStack_78;
  char acStack_5c [4];
  ulonglong uStack_58;
  
  uStack_58 = DAT_142221bc0 ^ (ulonglong)auStack_1b8;
  *param_2 = 0;
  param_2[1] = 0;
  param_2[2] = 0;
  param_2[3] = 0xf;
  *(undefined1 *)param_2 = 0;
  uStack_188 = 1;
  ppppuStack_180 = param_1;
  puStack_178 = param_2;
  uVar7 = FUN_140727d00(&ppppuStack_f0,_DAT_142212b48);
  puVar8 = (ulonglong *)FUN_140c2d110(uVar7,0,&UNK_141d5bc28,9);
  ppppuStack_170 = (undefined8 ****)*puVar8;
  uStack_168 = puVar8[1];
  pcStack_160 = (char *)puVar8[2];
  uStack_158 = puVar8[3];
  puVar8[2] = 0;
  puVar8[3] = 0xf;
  *(undefined1 *)puVar8 = 0;
  uStack_188 = 3;
  plVar9 = (longlong *)FUN_14078c5d0(&ppppuStack_170,&DAT_141cfef34,1);
  ppppuStack_130 = (undefined8 ****)*plVar9;
  lStack_128 = plVar9[1];
  lStack_120 = plVar9[2];
  uStack_118 = plVar9[3];
  plVar9[2] = 0;
  plVar9[3] = 0xf;
  *(undefined1 *)plVar9 = 0;
  uStack_188 = 7;
  pppppuVar12 = &ppppuStack_130;
  if (0xf < uStack_118) {
    pppppuVar12 = (undefined8 *****)ppppuStack_130;
  }
  FUN_14078c5d0(param_2,pppppuVar12,lStack_120);
  if (0xf < uStack_118) {
    if (0xfff < uStack_118 + 1) {
      if (0x1f < (ulonglong)((longlong)ppppuStack_130 + (-8 - (longlong)ppppuStack_130[-1]))) {
        uStack_198 = 0;
                    /* WARNING: Subroutine does not return */
        FUN_141770bb8(0,0,0,0);
      }
    }
    thunk_FUN_1417db760();
  }
  if (0xf < uStack_158) {
    if (0xfff < uStack_158 + 1) {
      if (0x1f < (ulonglong)((longlong)ppppuStack_170 + (-8 - (longlong)ppppuStack_170[-1]))) {
        uStack_198 = 0;
                    /* WARNING: Subroutine does not return */
        FUN_141770bb8(0,0,0,0);
      }
    }
    thunk_FUN_1417db760();
  }
  uVar3 = _UNK_141c37d78;
  pcVar2 = _DAT_141c37d70;
  pcStack_160 = _DAT_141c37d70;
  uStack_158 = _UNK_141c37d78;
  ppppuStack_170 = (undefined8 ****)((ulonglong)ppppuStack_170 & 0xffffffffffffff00);
  if (0xf < uStack_d8) {
    if (0xfff < uStack_d8 + 1) {
      if (0x1f < (ulonglong)((longlong)ppppuStack_f0 + (-8 - (longlong)ppppuStack_f0[-1]))) {
        uStack_198 = 0;
                    /* WARNING: Subroutine does not return */
        FUN_141770bb8(0,0,0,0);
      }
    }
    thunk_FUN_1417db760();
  }
  pppppuVar12 = param_1 + 1;
  ppppuVar1 = param_1[3];
  if (6 < 0x7fffffffffffffffU - (longlong)ppppuVar1) {
    if ((undefined8 ****)0xf < param_1[4]) {
      pppppuVar12 = (undefined8 *****)*pppppuVar12;
    }
    ppppuStack_170 = (undefined8 *****)0x0;
    uStack_168 = 0;
    pcStack_160 = (char *)0x0;
    uStack_158 = 0;
    uVar16 = (longlong)ppppuVar1 + 7;
    uVar15 = 0xf;
    pppppuVar10 = &ppppuStack_170;
    if (0xf < uVar16) {
      uVar15 = uVar16 | 0xf;
      if (uVar15 < 0x8000000000000000) {
        if (uVar15 < 0x16) {
          uVar15 = 0x16;
        }
      }
      else {
        uVar15 = 0x7fffffffffffffff;
      }
      pppppuVar10 = (undefined8 *****)FUN_140607280(uVar15 + 1);
      ppppuStack_170 = pppppuVar10;
    }
    pcStack_160 = (char *)uVar16;
    uStack_158 = uVar15;
    *(undefined4 *)pppppuVar10 = _UNK_141d5bdf8;
    *(undefined2 *)((longlong)pppppuVar10 + 4) = _UNK_141d5bdfc;
    *(undefined1 *)((longlong)pppppuVar10 + 6) = UNK_141d5bdfe;
    FUN_14196d7f0((longlong)pppppuVar10 + 7,pppppuVar12,ppppuVar1);
    *(undefined1 *)((longlong)pppppuVar10 + uVar16) = 0;
    uStack_188 = 0xf;
    plVar9 = (longlong *)FUN_14078c5d0(&ppppuStack_170,&DAT_141cfef34,1);
    ppppuStack_130 = (undefined8 ****)*plVar9;
    lStack_128 = plVar9[1];
    lStack_120 = plVar9[2];
    uStack_118 = plVar9[3];
    plVar9[2] = 0;
    plVar9[3] = 0xf;
    *(undefined1 *)plVar9 = 0;
    uStack_188 = 0x1f;
    pppppuVar12 = &ppppuStack_130;
    if (0xf < uStack_118) {
      pppppuVar12 = (undefined8 *****)ppppuStack_130;
    }
    FUN_14078c5d0(param_2,pppppuVar12,lStack_120);
    if (0xf < uStack_118) {
      if (0xfff < uStack_118 + 1) {
        if (0x1f < (ulonglong)((longlong)ppppuStack_130 + (-8 - (longlong)ppppuStack_130[-1]))) {
          uStack_198 = 0;
                    /* WARNING: Subroutine does not return */
          FUN_141770bb8(0,0,0,0);
        }
      }
      thunk_FUN_1417db760();
    }
    if (0xf < uStack_158) {
      if (0xfff < uStack_158 + 1) {
        if (0x1f < (ulonglong)((longlong)ppppuStack_170 + (-8 - (longlong)ppppuStack_170[-1]))) {
          uStack_198 = 0;
                    /* WARNING: Subroutine does not return */
          FUN_141770bb8(0,0,0,0);
        }
      }
      thunk_FUN_1417db760();
    }
    uVar6 = FUN_140a21f40();
    if (*(int *)(*(longlong *)(*(longlong *)(unaff_GS_OFFSET + 0x58) + (ulonglong)DAT_14250aa00 * 8)
                + 8) < iRam0000000142402b44) {
      FUN_14175e344(0x142402b44);
      if (iRam0000000142402b44 == -1) {
        FUN_14175e284(&UNK_141bfb520);
        FUN_14175e2d8(0x142402b44);
      }
    }
    uVar7 = FUN_140978910();
    uVar5 = func_0x00014097bd00(uVar7);
    uVar7 = FUN_140ca4600(alStack_90,uVar5);
    uVar11 = func_0x000140dbebe0(&ppppuStack_f0,uVar6);
    puVar8 = (ulonglong *)FUN_140c2d110(uVar11,0,&UNK_141d5bc88,0xb);
    uStack_110 = *puVar8;
    uStack_108 = puVar8[1];
    pcStack_100 = (char *)puVar8[2];
    uStack_f8 = puVar8[3];
    puVar8[2] = 0;
    puVar8[3] = 0xf;
    *(undefined1 *)puVar8 = 0;
    uStack_188 = 0x3f;
    plVar9 = (longlong *)FUN_14078c5d0(&uStack_110,&DAT_141d01474,1);
    lStack_b0 = *plVar9;
    lStack_a8 = plVar9[1];
    lStack_a0 = plVar9[2];
    uStack_98 = plVar9[3];
    plVar9[2] = 0;
    plVar9[3] = 0xf;
    *(undefined1 *)plVar9 = 0;
    uStack_188 = 0x7f;
    FUN_140972b20(&ppppuStack_d0,uStack_184,&lStack_b0,uVar7);
    uStack_188 = 0xff;
    puVar8 = (ulonglong *)FUN_14078c5d0(&ppppuStack_d0,&DAT_141d01474,1);
    ppppuStack_150 = (undefined8 ****)*puVar8;
    uStack_148 = puVar8[1];
    pcStack_140 = (char *)puVar8[2];
    uStack_138 = puVar8[3];
    puVar8[2] = 0;
    puVar8[3] = 0xf;
    *(undefined1 *)puVar8 = 0;
    uStack_188 = 0x1ff;
    uVar7 = 0x142214bd0;
    if (0xf < uRam0000000142214be8) {
      uVar7 = uRam0000000142214bd0;
    }
    puVar8 = (ulonglong *)FUN_14078c5d0(&ppppuStack_150,uVar7,uRam0000000142214be0);
    ppppuStack_170 = (undefined8 ****)*puVar8;
    uStack_168 = puVar8[1];
    pcStack_160 = (char *)puVar8[2];
    uStack_158 = puVar8[3];
    puVar8[2] = 0;
    puVar8[3] = 0xf;
    *(undefined1 *)puVar8 = 0;
    uStack_188 = 0x3ff;
    plVar9 = (longlong *)FUN_14078c5d0(&ppppuStack_170,&DAT_141cfef34,1);
    ppppuStack_130 = (undefined8 ****)*plVar9;
    lStack_128 = plVar9[1];
    lStack_120 = plVar9[2];
    uStack_118 = plVar9[3];
    plVar9[2] = 0;
    plVar9[3] = 0xf;
    *(undefined1 *)plVar9 = 0;
    uVar19 = 0x7ff;
    uStack_188 = 0x7ff;
    pppppuVar12 = &ppppuStack_130;
    if (0xf < uStack_118) {
      pppppuVar12 = (undefined8 *****)ppppuStack_130;
    }
    FUN_14078c5d0(param_2,pppppuVar12,lStack_120);
    if (0xf < uStack_118) {
      if (0xfff < uStack_118 + 1) {
        if (0x1f < (ulonglong)((longlong)ppppuStack_130 + (-8 - (longlong)ppppuStack_130[-1]))) {
          uStack_198 = 0;
                    /* WARNING: Subroutine does not return */
          FUN_141770bb8(0,0,0,0);
        }
      }
      thunk_FUN_1417db760();
    }
    if (0xf < uStack_158) {
      if (0xfff < uStack_158 + 1) {
        if (0x1f < (ulonglong)((longlong)ppppuStack_170 + (-8 - (longlong)ppppuStack_170[-1]))) {
          uStack_198 = 0;
                    /* WARNING: Subroutine does not return */
          FUN_141770bb8(0,0,0,0);
        }
      }
      thunk_FUN_1417db760();
    }
    pcStack_160 = pcVar2;
    uStack_158 = uVar3;
    ppppuStack_170 = (undefined8 ****)((ulonglong)ppppuStack_170 & 0xffffffffffffff00);
    if (0xf < uStack_138) {
      if (0xfff < uStack_138 + 1) {
        if (0x1f < (ulonglong)((longlong)ppppuStack_150 + (-8 - (longlong)ppppuStack_150[-1]))) {
          uStack_198 = 0;
                    /* WARNING: Subroutine does not return */
          FUN_141770bb8(0,0,0,0);
        }
      }
      thunk_FUN_1417db760();
    }
    pcStack_140 = pcVar2;
    uStack_138 = uVar3;
    ppppuStack_150 = (undefined8 ****)((ulonglong)ppppuStack_150 & 0xffffffffffffff00);
    if (0xf < uStack_b8) {
      if (0xfff < uStack_b8 + 1) {
        if (0x1f < (ulonglong)((longlong)ppppuStack_d0 + (-8 - (longlong)ppppuStack_d0[-1]))) {
          uStack_198 = 0;
                    /* WARNING: Subroutine does not return */
          FUN_141770bb8(0,0,0,0);
        }
      }
      thunk_FUN_1417db760();
    }
    pcStack_c0 = pcVar2;
    uStack_b8 = uVar3;
    ppppuStack_d0 = (undefined8 ****)((ulonglong)ppppuStack_d0 & 0xffffffffffffff00);
    if (0xf < uStack_98) {
      if (0xfff < uStack_98 + 1) {
        if (0x1f < (lStack_b0 - *(longlong *)(lStack_b0 + -8)) - 8U) {
          uStack_198 = 0;
                    /* WARNING: Subroutine does not return */
          FUN_141770bb8(0,0,0,0);
        }
      }
      thunk_FUN_1417db760();
    }
    if (0xf < uStack_f8) {
      if (0xfff < uStack_f8 + 1) {
        if (0x1f < (uStack_110 - *(longlong *)(uStack_110 - 8)) - 8) {
          uStack_198 = 0;
                    /* WARNING: Subroutine does not return */
          FUN_141770bb8(0,0,0,0);
        }
      }
      thunk_FUN_1417db760();
    }
    pcStack_100 = pcVar2;
    uStack_f8 = uVar3;
    uStack_110 = uStack_110 & 0xffffffffffffff00;
    if (0xf < uStack_d8) {
      if (0xfff < uStack_d8 + 1) {
        if (0x1f < (ulonglong)((longlong)ppppuStack_f0 + (-8 - (longlong)ppppuStack_f0[-1]))) {
          uStack_198 = 0;
                    /* WARNING: Subroutine does not return */
          FUN_141770bb8(0,0,0,0);
        }
      }
      thunk_FUN_1417db760();
    }
    pcStack_e0 = pcVar2;
    uStack_d8 = uVar3;
    ppppuStack_f0 = (undefined8 ****)((ulonglong)ppppuStack_f0 & 0xffffffffffffff00);
    if (0xf < uStack_78) {
      if (0xfff < uStack_78 + 1) {
        if (0x1f < (alStack_90[0] - *(longlong *)(alStack_90[0] + -8)) - 8U) {
          uStack_198 = 0;
                    /* WARNING: Subroutine does not return */
          FUN_141770bb8(0,0,0,0);
        }
      }
      thunk_FUN_1417db760();
    }
    func_0x000140dc4270(ppppuStack_180,&ppppuStack_130);
    lVar4 = lStack_120;
    ppppuVar1 = ppppuStack_130;
    if (lStack_120 != 0) {
      if (0x7fffffffffffffffU - lStack_120 < 5) {
                    /* WARNING: Subroutine does not return */
        FUN_14063c1b0();
      }
      ppppuStack_180 = &ppppuStack_130;
      if (0xf < uStack_118) {
        ppppuStack_180 = ppppuStack_130;
      }
      ppppuStack_150 = (undefined8 *****)0x0;
      uStack_148 = 0;
      pcStack_140 = (char *)0x0;
      uStack_138 = 0;
      pcVar17 = (char *)(lStack_120 + 5);
      uVar16 = 0xf;
      pppppuVar12 = &ppppuStack_150;
      if ((char *)0xf < pcVar17) {
        uVar16 = (ulonglong)pcVar17 | 0xf;
        if (uVar16 < 0x8000000000000000) {
          if (uVar16 < 0x16) {
            uVar16 = 0x16;
          }
        }
        else {
          uVar16 = 0x7fffffffffffffff;
        }
        pppppuVar12 = (undefined8 *****)FUN_140607280(uVar16 + 1);
        ppppuStack_150 = pppppuVar12;
      }
      pcStack_140 = pcVar17;
      uStack_138 = uVar16;
      *(undefined4 *)pppppuVar12 = _UNK_141d5be00;
      *(undefined1 *)((longlong)pppppuVar12 + 4) = UNK_141d5be04;
      FUN_14196d7f0((longlong)pppppuVar12 + 5,ppppuStack_180,lVar4);
      *(char *)((longlong)pppppuVar12 + (longlong)pcVar17) = '\0';
      uStack_188 = 0x87ff;
      plVar9 = (longlong *)FUN_14078c5d0(&ppppuStack_150,&DAT_141cfef34,1);
      ppppuStack_d0 = (undefined8 ****)*plVar9;
      lStack_c8 = plVar9[1];
      pcStack_c0 = (char *)plVar9[2];
      uStack_b8 = plVar9[3];
      plVar9[2] = 0;
      plVar9[3] = 0xf;
      *(undefined1 *)plVar9 = 0;
      uVar19 = 0x187ff;
      uStack_188 = 0x187ff;
      pppppuVar12 = &ppppuStack_d0;
      if (0xf < uStack_b8) {
        pppppuVar12 = (undefined8 *****)ppppuStack_d0;
      }
      FUN_14078c5d0(param_2,pppppuVar12,pcStack_c0);
      if (0xf < uStack_b8) {
        FUN_140635e20(&ppppuStack_d0,ppppuStack_d0);
      }
      if (0xf < uStack_138) {
        FUN_140635e20(&ppppuStack_150,ppppuStack_150);
      }
    }
    uVar7 = FUN_140978910();
    pcStack_100 = (char *)_DAT_141cb9a30;
    uStack_f8 = _UNK_141cb9a38;
    uStack_110 = _UNK_141cfba48;
    uStack_108 = (ulonglong)_UNK_141cfba50;
    piVar13 = (int *)FUN_14097a2d0(uVar7,&uStack_110);
    if (*piVar13 == 0) {
      FUN_141277040(piVar13,0);
    }
    pcVar17 = acStack_5c + 1;
    uVar16 = (ulonglong)(uint)piVar13[4];
    do {
      pcVar17 = pcVar17 + -1;
      uVar15 = uVar16 / 10;
      *pcVar17 = (char)uVar16 + (char)uVar15 * -10 + '0';
      uVar16 = uVar15;
    } while ((int)uVar15 != 0);
    ppppuStack_150 = (undefined8 ****)0x0;
    uStack_148 = 0;
    pcStack_140 = (char *)0x0;
    uStack_138 = 0;
    if (pcVar17 == acStack_5c + 1) {
      pcStack_140 = pcVar2;
      uStack_138 = uVar3;
      ppppuStack_150 = (undefined8 ****)(uVar15 & 0xff);
    }
    else {
      pcVar18 = acStack_5c + (1 - (longlong)pcVar17);
      if ((char *)0x7fffffffffffffff < pcVar18) {
                    /* WARNING: Subroutine does not return */
        FUN_14063c1b0();
      }
      if (pcVar18 < (char *)0x10) {
        uStack_138 = 0xf;
        pcStack_140 = pcVar18;
        FUN_14196d7f0(&ppppuStack_150,pcVar17,pcVar18);
        *(char *)((longlong)&ppppuStack_150 + (longlong)pcVar18) = '\0';
      }
      else {
        uVar15 = (ulonglong)pcVar18 | 0xf;
        uVar16 = 0x7fffffffffffffff;
        if ((uVar15 < 0x8000000000000000) && (uVar16 = uVar15, uVar15 < 0x16)) {
          uVar16 = 0x16;
        }
        ppppuVar14 = (undefined8 ****)FUN_140607280(uVar16 + 1);
        ppppuStack_150 = ppppuVar14;
        pcStack_140 = pcVar18;
        uStack_138 = uVar16;
        FUN_14196d7f0(ppppuVar14,pcVar17,pcVar18);
        *(char *)((longlong)ppppuVar14 + (longlong)pcVar18) = '\0';
      }
    }
    uStack_188 = uVar19 | 0x3000;
    puVar8 = (ulonglong *)FUN_140c2d110(&ppppuStack_150,0,&UNK_141d5be08,4);
    ppppuStack_170 = (undefined8 ****)*puVar8;
    uStack_168 = puVar8[1];
    pcStack_160 = (char *)puVar8[2];
    uStack_158 = puVar8[3];
    puVar8[2] = 0;
    puVar8[3] = 0xf;
    *(undefined1 *)puVar8 = 0;
    uStack_188 = uVar19 | 0x7000;
    plVar9 = (longlong *)FUN_14078c5d0(&ppppuStack_170,&DAT_141cfef34,1);
    ppppuStack_f0 = (undefined8 ****)*plVar9;
    lStack_e8 = plVar9[1];
    pcStack_e0 = (char *)plVar9[2];
    uStack_d8 = plVar9[3];
    plVar9[2] = 0;
    plVar9[3] = 0xf;
    *(undefined1 *)plVar9 = 0;
    uStack_188 = uVar19 | 0x7800;
    pppppuVar12 = &ppppuStack_f0;
    if (0xf < uStack_d8) {
      pppppuVar12 = (undefined8 *****)ppppuStack_f0;
    }
    FUN_14078c5d0(param_2,pppppuVar12,pcStack_e0);
    if (0xf < uStack_d8) {
      if (0xfff < uStack_d8 + 1) {
        if (0x1f < (ulonglong)((longlong)ppppuStack_f0 + (-8 - (longlong)ppppuStack_f0[-1]))) {
          uStack_198 = 0;
                    /* WARNING: Subroutine does not return */
          FUN_141770bb8(0,0,0,0);
        }
      }
      thunk_FUN_1417db760();
    }
    if (0xf < uStack_158) {
      FUN_140635e20(&ppppuStack_170,ppppuStack_170);
    }
    pcStack_160 = pcVar2;
    uStack_158 = uVar3;
    ppppuStack_170 = (undefined8 ****)((ulonglong)ppppuStack_170 & 0xffffffffffffff00);
    if (0xf < uStack_138) {
      FUN_140635e20(&ppppuStack_150,ppppuStack_150);
    }
    pcStack_140 = pcVar2;
    uStack_138 = uVar3;
    ppppuStack_150 = (undefined8 ****)((ulonglong)ppppuStack_150 & 0xffffffffffffff00);
    if (0xf < uStack_f8) {
      if (0xfff < uStack_f8 + 1) {
        if (0x1f < (uStack_110 - *(longlong *)(uStack_110 - 8)) - 8) {
          uStack_198 = 0;
                    /* WARNING: Subroutine does not return */
          FUN_141770bb8(0,0,0,0);
        }
      }
      thunk_FUN_1417db760();
    }
    if (0xf < uStack_118) {
      pppppuVar12 = (undefined8 *****)ppppuVar1;
      if (0xfff < uStack_118 + 1) {
        pppppuVar12 = (undefined8 *****)ppppuVar1[-1];
        if (0x1f < (ulonglong)((longlong)ppppuVar1 + (-8 - (longlong)pppppuVar12))) {
          uStack_198 = 0;
                    /* WARNING: Subroutine does not return */
          FUN_141770bb8(0,0,0,0);
        }
      }
      thunk_FUN_1417db760(pppppuVar12);
    }
    FUN_14175e520(uStack_58 ^ (ulonglong)auStack_1b8);
    return;
  }
                    /* WARNING: Subroutine does not return */
  FUN_14063c1b0();
}


