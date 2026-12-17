
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

uint FUN_140a657b0(longlong param_1,longlong param_2,char param_3)

{
  byte bVar1;
  byte bVar2;
  longlong lVar3;
  char cVar4;
  ushort uVar5;
  undefined2 uVar6;
  short sVar7;
  undefined4 uVar8;
  int iVar9;
  uint uVar10;
  int iVar11;
  int iVar12;
  longlong lVar13;
  undefined8 uVar14;
  undefined8 uVar15;
  undefined8 **ppuVar16;
  undefined8 uVar17;
  ulonglong uVar18;
  ulonglong uVar19;
  short sVar20;
  longlong *plVar21;
  undefined8 *puVar22;
  ushort *puVar23;
  uint uVar24;
  uint uVar25;
  undefined8 *puVar26;
  int *piVar27;
  bool bVar28;
  float fVar29;
  undefined8 extraout_XMM0_Qa;
  undefined8 extraout_XMM0_Qa_00;
  undefined1 auStack_e8 [32];
  ulonglong uStack_c8;
  longlong lStack_b8;
  undefined8 **ppuStack_b0;
  undefined8 **ppuStack_a8;
  longlong lStack_a0;
  longlong lStack_98;
  longlong lStack_90;
  undefined8 *puStack_88;
  undefined8 uStack_80;
  undefined8 uStack_78;
  ulonglong uStack_70;
  undefined8 *puStack_68;
  undefined8 *puStack_60;
  longlong lStack_58;
  ulonglong uStack_50;
  ulonglong uStack_48;
  
  uStack_48 = DAT_14229bcc0 ^ (ulonglong)auStack_e8;
  if (param_2 == 0) {
    return 0;
  }
  lVar13 = FUN_140c36220();
  if (param_3 == '\0') {
    uVar5 = FUN_140c6d720(param_2);
    piVar27 = (int *)((ulonglong)uVar5 * 0x838 + *(longlong *)(lVar13 + 8));
    uVar14 = FUN_140a42a60();
    uVar6 = FUN_140c6d720(param_2);
    puVar23 = (ushort *)(param_2 + 0x58);
  }
  else {
    piVar27 = (int *)((ulonglong)*(ushort *)(param_2 + 0x50) * 0x838 + *(longlong *)(lVar13 + 8));
    uVar14 = FUN_140a42a60();
    puVar23 = (ushort *)(param_2 + 0x5a);
    uVar6 = *(undefined2 *)(param_2 + 0x50);
  }
  lStack_b8 = FUN_140a42900(uVar14,uVar6,0);
  if (piVar27 == (int *)0x0) {
    return 0;
  }
  if (lStack_b8 == 0) {
    return 0;
  }
  iVar11 = piVar27[0x19];
  uVar24 = (uint)*puVar23;
  if ((iVar11 == 2) || (iVar11 == 5)) {
    uVar24 = ((uint)(*puVar23 >> 3) + (uint)*(byte *)((longlong)piVar27 + 0x61)) *
             *(int *)(lStack_b8 + 0x68) + (uint)*(byte *)(piVar27 + 0x18) + (uVar24 & 7);
LAB_140a6595e:
    if (iVar11 == 1) {
LAB_140a65967:
      if (((*(byte *)(piVar27 + 0xcf) & 1) != 0) && ((*(byte *)(param_2 + 0x52) & 0x40) != 0)) {
        uStack_80 = 0;
        uStack_78 = 1;
        uStack_70 = 0xf;
        puStack_88 = (undefined8 *)0x7c;
        FUN_1412c44a0(&lStack_a0,piVar27 + 0xd0,&puStack_88);
        if (0xf < uStack_70) {
          if ((0xfff < uStack_70 + 1) &&
             (0x1f < (ulonglong)((longlong)puStack_88 + (-8 - puStack_88[-1])))) {
            uStack_c8 = 0;
                    /* WARNING: Subroutine does not return */
            FUN_1417c8738(0,0,0,0);
          }
          thunk_FUN_141833360();
        }
        uStack_78 = 0;
        uStack_70 = 0xf;
        puStack_88 = (undefined8 *)((ulonglong)puStack_88 & 0xffffffffffffff00);
        lVar13 = lStack_98 - lStack_a0 >> 5;
        if (lVar13 != 0) {
          uVar25 = (int)lVar13 - 1;
          if ((*(byte *)(piVar27 + 0xcf) & 2) != 0) {
            uVar25 = uVar25 * 2 - 1;
          }
          uVar10 = piVar27[0x59];
          uVar14 = FUN_140991290();
          uVar8 = FUN_140df73c0(uVar14);
          uVar19 = FUN_140df76e0(uVar8);
          uVar19 = ((uVar19 & 0xffffffff) / (ulonglong)uVar10) % (ulonglong)uVar25;
          lVar13 = lStack_98 - lStack_a0 >> 5;
          if (lVar13 - 1U <= uVar19) {
            iVar11 = (int)lVar13;
            uVar19 = (ulonglong)((iVar11 - (int)(uVar19 % (ulonglong)(iVar11 - 1))) - 3);
          }
          uStack_80 = 0;
          uStack_78 = 1;
          uStack_70 = 0xf;
          puStack_88 = (undefined8 *)0x2c;
          FUN_1412c44a0(&puStack_68,uVar19 * 0x20 + lStack_a0,&puStack_88);
          if (0xf < uStack_70) {
            if ((0xfff < uStack_70 + 1) &&
               (0x1f < (ulonglong)((longlong)puStack_88 + (-8 - puStack_88[-1])))) {
              uStack_c8 = 0;
                    /* WARNING: Subroutine does not return */
              FUN_1417c8738(0,0,0,0);
            }
            thunk_FUN_141833360();
          }
          if (1 < (ulonglong)((longlong)puStack_60 - (longlong)puStack_68 >> 5)) {
            iVar11 = *(int *)(lStack_b8 + 0x68);
            plVar21 = puStack_68 + 4;
            if (0xf < (ulonglong)puStack_68[7]) {
              plVar21 = (longlong *)*plVar21;
            }
            puVar26 = puStack_68;
            if (0xf < (ulonglong)puStack_68[3]) {
              puVar26 = (undefined8 *)*puStack_68;
            }
            iVar12 = FUN_1417f105c(plVar21);
            iVar9 = FUN_1417f105c(puVar26);
            uVar24 = iVar11 * iVar12 + iVar9;
          }
          puVar22 = puStack_60;
          puVar26 = puStack_68;
          if (puStack_68 != (undefined8 *)0x0) {
            for (; puVar26 != puVar22; puVar26 = puVar26 + 4) {
              FUN_140654290(puVar26);
            }
            puVar26 = puStack_68;
            if ((0xfff < (lStack_58 - (longlong)puStack_68 & 0xffffffffffffffe0U)) &&
               (puVar26 = (undefined8 *)puStack_68[-1],
               0x1f < (ulonglong)((longlong)puStack_68 + (-8 - (longlong)puVar26)))) {
              uStack_c8 = 0;
                    /* WARNING: Subroutine does not return */
              FUN_1417c8738(0,0,0,0);
            }
            thunk_FUN_141833360(puVar26);
          }
        }
        lVar3 = lStack_98;
        lVar13 = lStack_a0;
        if (lStack_a0 != 0) {
          for (; lVar13 != lVar3; lVar13 = lVar13 + 0x20) {
            FUN_140654290(lVar13);
          }
          lVar13 = lStack_a0;
          if ((0xfff < (lStack_90 - lStack_a0 & 0xffffffffffffffe0U)) &&
             (lVar13 = *(longlong *)(lStack_a0 + -8), 0x1f < (lStack_a0 - lVar13) - 8U)) {
            uStack_c8 = 0;
                    /* WARNING: Subroutine does not return */
            FUN_1417c8738(0,0,0,0);
          }
          thunk_FUN_141833360(lVar13);
        }
      }
    }
  }
  else {
    if ((iVar11 == 3) || (iVar11 == 8)) {
      uVar24 = (uint)*(byte *)(piVar27 + 0x18) +
               (uint)*(byte *)((longlong)piVar27 + 0x61) * *(int *)(lStack_b8 + 0x68) + uVar24;
      goto LAB_140a6595e;
    }
    if ((iVar11 != 7) && (iVar11 != 10)) {
      if ((iVar11 == 4) || (iVar11 == 9)) {
        uVar24 = (uint)*(byte *)((longlong)piVar27 + 0x61) * *(int *)(lStack_b8 + 0x68) +
                 (uint)*(byte *)(piVar27 + 0x18);
        goto LAB_140a65bed;
      }
      if (iVar11 != 1) {
        if (iVar11 == 6) {
          uVar24 = ((uint)*(ushort *)(param_2 + 0x56) * -0xbc03 - 0x1613d >> 0x10 & 3) +
                   (uint)*(byte *)((longlong)piVar27 + 0x61) * *(int *)(lStack_b8 + 0x68) +
                   (uint)*(byte *)(piVar27 + 0x18);
        }
        goto LAB_140a65bed;
      }
      uVar24 = (uint)*(byte *)((longlong)piVar27 + 0x61) * *(int *)(lStack_b8 + 0x68) +
               (uint)*(byte *)(piVar27 + 0x18);
      goto LAB_140a65967;
    }
    uVar24 = (uint)*(byte *)(piVar27 + 0x18) +
             (uint)*(byte *)((longlong)piVar27 + 0x61) * *(int *)(lStack_b8 + 0x68) + uVar24;
  }
LAB_140a65bed:
  if ((piVar27[0x19] != 4) && (piVar27[0x19] != 9)) {
LAB_140a65d27:
    uVar25 = uVar24;
    if (param_3 == '\0') goto LAB_140a660d1;
LAB_140a65df4:
    piVar27 = (int *)0x0;
    if (*(short *)(param_2 + 0x50) != 0) {
      piVar27 = (int *)FUN_140c6c4f0(param_2);
    }
    sVar7 = *(short *)(param_2 + 0x50);
    if (sVar7 == 0xde4) {
      if ((*(ushort *)(param_2 + 0x52) & 0x100) == 0) {
LAB_140a65e40:
        sVar20 = sVar7;
        if ((sVar7 == 0x25fc) && (sVar20 = 0x25fc, (*(ushort *)(param_2 + 0x52) & 0x100) != 0)) {
          uVar24 = uVar24 + 0x40;
        }
        else {
          if ((sVar7 == 0x24a6) && (sVar7 = sVar20, (*(ushort *)(param_2 + 0x52) & 0x100) != 0)) {
            uVar24 = uVar24 + 0x40;
          }
          if (sVar7 == 0x1d22) {
            if ((*(ushort *)(param_2 + 0x52) & 0x100) != 0) {
              uVar24 = uVar24 + 0x40;
            }
          }
          else if (sVar7 == 0x1a0c) {
            uVar24 = (*(byte *)(param_2 + 0x54) >> 1 & 1) + uVar24;
          }
        }
      }
      else {
        uVar24 = uVar24 + 0x20;
      }
    }
    else {
      if ((sVar7 != 0x25fa) || ((*(ushort *)(param_2 + 0x52) & 0x100) == 0)) goto LAB_140a65e40;
      uVar24 = uVar24 + 0x40;
    }
    uVar25 = uVar24;
    if (piVar27 != (int *)0x0) {
      if (((char)piVar27[0x1bc] != '\0') && ((*(ushort *)(param_2 + 0x52) & 0x100) != 0)) {
        uVar24 = uVar24 + piVar27[0x1bd];
      }
      iVar11 = piVar27[1];
      uVar25 = uVar24;
      if (iVar11 == 0x16) {
        if (*(char *)(param_2 + 0xb8) != '\0') {
          *(undefined1 *)(param_2 + 0xb8) = 0;
          if (piVar27[0x19] == 5) {
            if ((*(ushort *)(param_2 + 0x52) & 0x100) == 0) {
              FUN_140c744e0(param_2,0x100);
            }
            uVar14 = FUN_140b3c030();
            ppuStack_a8 = &puStack_88;
            uVar17 = FUN_14062cbe0(&puStack_88,piVar27 + 0x50);
            uVar15 = FUN_140c6e4f0(param_2,&ppuStack_b0);
            FUN_140b51a40(uVar14,uVar15,uVar17);
          }
          else {
            cVar4 = FUN_140c70ef0(param_2);
            if (cVar4 == '\0') {
              uVar14 = FUN_140b3c030();
              ppuStack_b0 = &puStack_88;
              uVar17 = FUN_14062cbe0(&puStack_88,piVar27 + 0x50);
              uVar15 = FUN_140c6e4f0(param_2,&ppuStack_a8);
              FUN_140b51a40(uVar14,uVar15,uVar17);
            }
            FUN_140c74450(param_2,piVar27[0x59]);
          }
        }
        cVar4 = FUN_140c70ef0(param_2);
        if ((cVar4 != '\0') || ((*(ushort *)(param_2 + 0x52) & 0x100) != 0)) {
          if (piVar27[0x19] == 5) {
            uVar25 = piVar27[0x59];
            goto LAB_140a667de;
          }
LAB_140a65f91:
          uVar25 = uVar24 + 1;
          goto LAB_140a667de;
        }
        goto switchD_140a667b7_caseD_4;
      }
      if (iVar11 != 0x17) {
        if (iVar11 == 0x1c) {
          bVar1 = *(byte *)(param_2 + 0x55);
          bVar2 = *(byte *)(param_2 + 0x54);
          if (*(int *)(param_1 + 0x2a8) != -1) {
            uVar14 = FUN_140b3c030();
            lVar13 = FUN_140b3c5b0(uVar14);
            iVar11 = *(int *)(lVar13 + 8);
            uVar10 = bVar1 / 7;
            uVar10 = (bVar1 - uVar10 >> 1) + uVar10 >> 3;
            if ((((*(int *)(param_1 + 0x2a4) / iVar11) / 0xe <= (int)uVar10) &&
                ((int)uVar10 <= (*(int *)(param_1 + 0x2a0) / iVar11) / 0xe)) &&
               (*(int *)(param_1 + 0x2a4) % iVar11 <= (int)(uint)bVar2)) {
              if (*(int *)(param_1 + 0x2a0) % iVar11 < (int)(uint)bVar2) goto LAB_140a667de;
              goto LAB_140a65f91;
            }
          }
        }
        goto switchD_140a667b7_caseD_4;
      }
      if ((*(ushort *)(param_2 + 0x52) & 0x100) == 0) goto switchD_140a667b7_caseD_4;
      uVar25 = piVar27[0x59];
      uVar19 = FUN_140df76e0(0);
      if (((uVar19 & 0xffffffff) / (ulonglong)uVar25 & 1) != 0) {
        uVar25 = uVar24 + 1;
        goto LAB_140a667de;
      }
      goto LAB_140a66838;
    }
    goto switchD_140a667b7_caseD_4;
  }
  lVar13 = FUN_140c9a6b0(*(longlong *)(param_1 + 8) + 0x88,*(undefined1 *)(param_2 + 0x54),
                         *(byte *)(param_2 + 0x55) + 1);
  if ((lVar13 != 0) &&
     ((cVar4 = FUN_140c71070(lVar13,0,*(undefined8 *)(param_1 + 8),0), cVar4 != '\0' &&
      (cVar4 = FUN_140c71530(lVar13), cVar4 == '\0')))) {
    uVar24 = uVar24 + 3;
    goto LAB_140a65d27;
  }
  lVar13 = FUN_140c9a6b0(*(longlong *)(param_1 + 8) + 0x88,*(undefined1 *)(param_2 + 0x54),
                         *(byte *)(param_2 + 0x55) - 1);
  if (((lVar13 != 0) &&
      (cVar4 = FUN_140c71070(lVar13,0,*(undefined8 *)(param_1 + 8),1), cVar4 != '\0')) &&
     (cVar4 = FUN_140c71530(lVar13), cVar4 == '\0')) {
    uVar24 = uVar24 + 1;
    goto LAB_140a65d27;
  }
  lVar13 = FUN_140c9a6b0(*(longlong *)(param_1 + 8) + 0x88,*(byte *)(param_2 + 0x54) - 1,
                         *(undefined1 *)(param_2 + 0x55));
  if (((lVar13 != 0) &&
      (cVar4 = FUN_140c71070(lVar13,0,*(undefined8 *)(param_1 + 8),1), cVar4 != '\0')) &&
     (cVar4 = FUN_140c71530(lVar13), cVar4 == '\0')) goto LAB_140a65d27;
  lVar13 = FUN_140c9a6b0(*(longlong *)(param_1 + 8) + 0x88,*(byte *)(param_2 + 0x54) + 1,
                         *(undefined1 *)(param_2 + 0x55));
  if (((lVar13 != 0) &&
      (cVar4 = FUN_140c71070(lVar13,0,*(undefined8 *)(param_1 + 8),1), cVar4 != '\0')) &&
     (cVar4 = FUN_140c71530(lVar13), cVar4 == '\0')) {
    uVar24 = uVar24 + 2;
    goto LAB_140a65d27;
  }
  if (param_3 != '\0') {
    lVar13 = FUN_140c9a6b0(*(longlong *)(param_1 + 8) + 0x88,*(undefined1 *)(param_2 + 0x54),
                           *(byte *)(param_2 + 0x55) + 1);
    if ((lVar13 == 0) || (*(short *)(lVar13 + 0x50) == 0)) {
      lVar13 = FUN_140c9a6b0(*(longlong *)(param_1 + 8) + 0x88,*(undefined1 *)(param_2 + 0x54),
                             *(byte *)(param_2 + 0x55) - 1);
      if ((lVar13 == 0) || (*(short *)(lVar13 + 0x50) == 0)) {
        lVar13 = FUN_140c9a6b0(*(longlong *)(param_1 + 8) + 0x88,*(byte *)(param_2 + 0x54) - 1,
                               *(undefined1 *)(param_2 + 0x55));
        if ((lVar13 == 0) || (*(short *)(lVar13 + 0x50) == 0)) {
          lVar13 = FUN_140c9a6b0(*(longlong *)(param_1 + 8) + 0x88,*(byte *)(param_2 + 0x54) + 1,
                                 *(undefined1 *)(param_2 + 0x55));
          if ((lVar13 == 0) || (*(short *)(lVar13 + 0x50) == 0)) {
            uVar24 = uVar24 + 4;
          }
          else {
            uVar24 = uVar24 + 2;
          }
        }
      }
      else {
        uVar24 = uVar24 + 1;
      }
    }
    else {
      uVar24 = uVar24 + 3;
    }
    goto LAB_140a65df4;
  }
  if (piVar27[0x19] == 4) {
    uVar25 = uVar24 + 4;
  }
  else {
    uVar25 = uVar24 + 3;
  }
LAB_140a660d1:
  if (piVar27[1] == 0x91) {
    lVar13 = FUN_140c9a6b0(*(longlong *)(param_1 + 8) + 0x88,*(byte *)(param_2 + 0x54) - 1,
                           *(undefined1 *)(param_2 + 0x55));
    if ((lVar13 == 0) || (cVar4 = FUN_140c71430(lVar13), cVar4 == '\0')) {
      FUN_140c734c0(param_2,0x20);
    }
    else {
      FUN_140c744e0(param_2,0x20);
      lVar13 = FUN_140c9a6b0(*(longlong *)(param_1 + 8) + 0x88,*(byte *)(param_2 + 0x54) + 1,
                             *(undefined1 *)(param_2 + 0x55));
      if ((lVar13 != 0) && (cVar4 = FUN_140c71430(lVar13), cVar4 != '\0')) {
        uVar25 = uVar25 + 1;
      }
    }
  }
  if (*piVar27 == 0x125c) {
    lVar13 = FUN_140c9a6b0(*(longlong *)(param_1 + 8) + 0x88,*(byte *)(param_2 + 0x54) - 1,
                           *(undefined1 *)(param_2 + 0x55));
    if ((lVar13 == 0) || (cVar4 = FUN_140c71430(lVar13), cVar4 == '\0')) {
      FUN_140c734c0(param_2,0x20);
    }
    else {
      FUN_140c744e0(param_2,0x20);
    }
    uVar14 = FUN_140b3c030();
    lVar13 = FUN_140b3c390(uVar14);
    if (lVar13 != 0) {
      uVar14 = FUN_140b3c030();
      lVar13 = FUN_140b3c390(uVar14);
      cVar4 = FUN_140c16a00(lVar13 + 0x2f0,0x69e);
      if (cVar4 != '\0') {
        uVar25 = uVar25 + *(int *)(lStack_b8 + 0x68);
      }
    }
  }
  iVar11 = piVar27[0x1b];
  if (((((iVar11 == 3) || (iVar11 == 6)) || (iVar12 = *piVar27, iVar12 == 0x125a)) ||
      (((iVar12 - 0x12e2U & 0xfffffff9) == 0 && (iVar12 != 0x12e8)))) ||
     ((iVar11 - 0xbU & 0xfffffffd) == 0)) {
    uVar14 = FUN_140b3c030();
    lVar13 = FUN_140b3c390(uVar14);
    if (lVar13 != 0) {
      uVar14 = FUN_140b3c030();
      lVar13 = FUN_140b3c390(uVar14);
      if ((*(char *)(lVar13 + 0x2a4) == '\0') &&
         ((*piVar27 == 0x12e2 || ((*piVar27 - 0x12e4U & 0xfffffffd) == 0)))) {
        uVar25 = uVar25 + 0x10;
      }
    }
    if (*(char *)(param_2 + 0xb0) != '\0') {
      *(undefined1 *)(param_2 + 0xb0) = 0;
      cVar4 = FUN_140c718a0(param_2);
      if (cVar4 == '\0') {
        uVar14 = FUN_140c36220();
        uVar6 = FUN_140c6d720(param_2);
        lVar13 = FUN_140685510(uVar14,uVar6);
        FUN_14062cbe0(&puStack_68,lVar13 + 0x140);
        uVar14 = FUN_140b3c030();
        if (lStack_58 == 0) {
          ppuStack_b0 = &puStack_88;
          puStack_88 = (undefined8 *)0x0;
          uStack_80 = 0;
          uStack_78 = 0;
          uStack_70 = 0;
          puStack_88 = (undefined8 *)FUN_14061f3e0(0x20);
          uStack_78 = 0x13;
          uStack_70 = 0x1f;
          *puStack_88 = 0x61672f6f69647561;
          puStack_88[1] = 0x2e6e65706f5f6574;
          *(undefined2 *)(puStack_88 + 2) = 0x6177;
          *(undefined1 *)((longlong)puStack_88 + 0x12) = 0x76;
          *(undefined1 *)((longlong)puStack_88 + 0x13) = 0;
          uVar17 = FUN_140c6e4f0(param_2,&ppuStack_a8);
          ppuVar16 = &puStack_88;
        }
        else {
          ppuStack_b0 = &puStack_88;
          ppuVar16 = (undefined8 **)FUN_14062cbe0(&puStack_88,&puStack_68);
          uVar17 = FUN_140c6e4f0(param_2,&ppuStack_a8);
        }
        FUN_140b51a40(uVar14,uVar17,ppuVar16);
        if (0xf < uStack_50) {
          if ((0xfff < uStack_50 + 1) &&
             (0x1f < (ulonglong)((longlong)puStack_68 + (-8 - puStack_68[-1])))) goto LAB_140a6778c;
          thunk_FUN_141833360();
        }
      }
      FUN_140c744a0(param_2,200);
    }
    cVar4 = FUN_140c718a0(param_2);
    if (cVar4 == '\0') {
      cVar4 = FUN_140c6c460(param_2);
      if (cVar4 != '\0') {
        uVar14 = FUN_140c36220();
        uVar6 = FUN_140c6d720(param_2);
        lVar13 = FUN_140685510(uVar14,uVar6);
        FUN_14062cbe0(&puStack_68,lVar13 + 0x140);
        if (lStack_58 == 0) {
          uVar14 = FUN_140b3c030();
          ppuStack_b0 = &puStack_88;
          puStack_88 = (undefined8 *)0x0;
          uStack_80 = 0;
          uStack_78 = 0;
          uStack_70 = 0;
          puStack_88 = (undefined8 *)FUN_14061f3e0(0x20);
          uStack_78 = 0x14;
          uStack_70 = 0x1f;
          *puStack_88 = 0x61672f6f69647561;
          puStack_88[1] = 0x65736f6c635f6574;
          *(undefined4 *)(puStack_88 + 2) = 0x7661772e;
          *(undefined1 *)((longlong)puStack_88 + 0x14) = 0;
          uVar17 = FUN_140c6e4f0(param_2,&ppuStack_a8);
          FUN_140b51a40(uVar14,uVar17,&puStack_88);
        }
        if (0xf < uStack_50) {
          if ((0xfff < uStack_50 + 1) &&
             (0x1f < (ulonglong)((longlong)puStack_68 + (-8 - puStack_68[-1])))) {
LAB_140a6778c:
            uStack_c8 = 0;
                    /* WARNING: Subroutine does not return */
            FUN_1417c8738(0,0,0,0);
          }
          thunk_FUN_141833360();
        }
      }
    }
    else {
      uVar25 = uVar25 + 1;
    }
  }
  sVar7 = FUN_140c6d720(param_2);
  if ((sVar7 == 0xcd0) && (cVar4 = FUN_140c6c460(param_2), cVar4 != '\0')) {
    FUN_140c74740(param_2,0x20);
  }
  sVar7 = FUN_140c6d720(param_2);
  uVar24 = uVar25;
  if ((sVar7 == 0x122e) && ((*(byte *)(param_2 + 0x52) & 0x40) != 0)) {
    uVar24 = uVar25 + 1;
    if ((*(longlong *)(param_2 + 0x78) == 0) || (uVar10 = FUN_140c83e10(), uVar10 < 0xe10)) {
      if (*(longlong *)(param_2 + 0x78) != 0) {
        iVar11 = FUN_140c83e10();
        iVar12 = FUN_1412c2bb0(0,100);
        if (iVar12 < (iVar11 * 100) / 0xe10) goto LAB_140a66542;
      }
    }
    else {
LAB_140a66542:
      uVar24 = uVar25 + 2;
    }
  }
  sVar7 = FUN_140c6d720(param_2);
  if (sVar7 == 0xeba) {
    uVar25 = uVar24 + 1;
    if ((*(byte *)(param_2 + 0x52) & 0x40) == 0) {
      uVar25 = uVar24;
    }
    uVar24 = uVar25;
    cVar4 = FUN_140c6c460(param_2);
    if (cVar4 != '\0') {
      FUN_140c734c0(param_2,0x40);
    }
  }
  iVar11 = *piVar27;
  if (iVar11 == 0x2436) {
    if ((*(byte *)(param_2 + 0x52) & 0x20) != 0) {
LAB_140a66599:
      uVar24 = uVar24 + 1;
    }
  }
  else if (((iVar11 == 0x1eba) || (iVar11 == 0x2346)) || (iVar11 == 0x23f0)) {
    uVar5 = *(ushort *)(param_2 + 0x52);
    if ((uVar5 & 0x100) == 0) {
      if ((uVar5 & 0x200) != 0) {
        uVar24 = uVar24 + 2;
      }
    }
    else {
      if ((uVar5 & 0x200) == 0) goto LAB_140a66599;
      uVar24 = uVar24 + 3;
    }
  }
  if ((piVar27[1] == 0x67) && (*(longlong *)(param_2 + 0x78) != 0)) {
    uVar24 = uVar24 + *(byte *)(*(longlong *)(param_2 + 0x78) + 0x80);
  }
  sVar7 = FUN_140c6d720(param_2);
  if ((sVar7 == 0x1ce2) && ((*(byte *)(param_2 + 0x52) & 0x40) != 0)) {
    uVar24 = uVar24 + 1;
  }
  sVar7 = FUN_140c6d720(param_2);
  if ((sVar7 == 0xeb8) && ((*(byte *)(param_2 + 0x52) & 0x40) != 0)) {
    uVar24 = uVar24 + 1;
  }
  sVar7 = FUN_140c6d720(param_2);
  if ((sVar7 == 0xcd2) && (cVar4 = FUN_140c718a0(param_2), cVar4 != '\0')) {
    uVar24 = uVar24 + 1;
  }
  sVar7 = FUN_140c6d720(param_2);
  if ((sVar7 == 0xdec) && ((*(byte *)(param_2 + 0x52) & 0x40) != 0)) {
    uVar24 = uVar24 + 0x20;
  }
  sVar7 = FUN_140c6d720(param_2);
  if ((sVar7 == 0x24a4) && ((*(ushort *)(param_2 + 0x52) & 0x100) != 0)) {
    uVar24 = uVar24 + 0x40;
  }
  sVar7 = FUN_140c6d720(param_2);
  if (sVar7 == 0x1260) {
    uVar14 = FUN_140b3c030();
    lVar13 = FUN_140b3c390(uVar14);
    if (lVar13 != 0) {
      uVar14 = FUN_140b3c030();
      lVar13 = FUN_140b3c390(uVar14);
      if (*(char *)(lVar13 + 800) != '\0') {
        uVar25 = FUN_140df76e0(0);
        uVar24 = uVar24 + (uVar25 / 100 & 1) + 1;
      }
    }
  }
  sVar7 = FUN_140c6d720(param_2);
  if (sVar7 == 0x1264) {
    uVar14 = FUN_140b3c030();
    lVar13 = FUN_140b3c390(uVar14);
    if (lVar13 != 0) {
      uVar14 = FUN_140b3c030();
      lVar13 = FUN_140b3c390(uVar14);
      if (*(char *)(lVar13 + 0x321) != '\0') {
        uVar24 = uVar24 + 1;
      }
    }
  }
  sVar7 = FUN_140c6d720(param_2);
  if (sVar7 == 0x32b6) {
    uVar14 = FUN_140b3c030();
    lVar13 = FUN_140b3c390(uVar14);
    if (lVar13 != 0) {
      uVar14 = FUN_140b3c030();
      cVar4 = FUN_140b3fc30(uVar14);
      if (cVar4 == '\0') {
        uVar24 = uVar24 + 1;
      }
    }
  }
  sVar7 = FUN_140c6d720(param_2);
  if ((sVar7 == 0x2436) && ((*(byte *)(param_2 + 0x52) & 0x40) == 0)) {
    uVar24 = uVar24 + 1;
  }
  sVar7 = FUN_140c6d720(param_2);
  if ((sVar7 == 0x2482) && (*(longlong *)(param_2 + 0x78) != 0)) {
    uVar24 = uVar24 + *(int *)(*(longlong *)(param_2 + 0x78) + 0x7c);
  }
  if (((char)piVar27[0x1bc] != '\0') && ((*(byte *)(param_2 + 0x52) & 0x40) != 0)) {
    uVar24 = uVar24 + piVar27[0x1bd];
  }
  uVar25 = uVar24;
  switch(piVar27[1]) {
  case 3:
    uVar14 = FUN_140b3c030();
    lVar13 = FUN_140b3c390(uVar14);
    if ((lVar13 == 0) || (*(longlong *)(param_2 + 0x78) == 0)) {
LAB_140a66a76:
      uVar25 = uVar24 + 2;
    }
    else {
      iVar11 = *(int *)(*(longlong *)(param_2 + 0x78) + 0xc);
      uVar14 = FUN_140b3c030();
      lVar13 = FUN_140b3c390(uVar14);
      if (iVar11 == *(int *)(lVar13 + 0x144)) {
        uVar25 = uVar24 + 3;
      }
      else {
        uVar14 = *(undefined8 *)(param_2 + 0x78);
        uVar17 = FUN_140b3c030();
        lVar13 = FUN_140b3c390(uVar17);
        cVar4 = FUN_140c84100(uVar14,*(undefined4 *)(lVar13 + 0x144),0,1);
        if (cVar4 == '\0') goto LAB_140a66a76;
        uVar25 = uVar24 + 1;
      }
    }
    sVar7 = FUN_140c6d720(param_2);
    if ((sVar7 == 0x1382) && (*(longlong *)(param_2 + 0x78) != 0)) {
      if ((*(byte *)(*(longlong *)(param_2 + 0x78) + 9) & 0x40) != 0) {
        uVar25 = uVar25 + 0x10;
      }
      goto LAB_140a667de;
    }
    break;
  case 7:
  case 0x18:
  case 0x6c:
    cVar4 = FUN_140c718a0(param_2);
    if (cVar4 != '\0') {
      lVar13 = FUN_140c6c5d0(param_2);
      if (*(int *)(lVar13 + 0x58) == 0x14) {
        uVar25 = uVar24 + 2;
      }
      else {
        iVar11 = piVar27[0x19];
        if (((iVar11 == 3) || (iVar11 == 7)) || (iVar11 == 10)) {
          uVar25 = uVar24 + *(int *)(lStack_b8 + 0x68);
          goto LAB_140a667de;
        }
        uVar25 = uVar24 + 1;
      }
    }
    break;
  case 0xb:
  case 0x26:
    if ((*(byte *)(param_2 + 0x52) & 0x40) != 0) {
      FUN_140c734c0(param_2,0x40);
      sVar7 = FUN_140c6d720(param_2);
      if ((sVar7 != 0x147e) &&
         ((sVar7 = FUN_140c6d720(param_2), sVar7 != 0x3ce || (*(int *)(param_1 + 700) < 7)))) {
        uVar14 = FUN_140b3c030();
        ppuStack_b0 = &puStack_88;
        uVar17 = FUN_14062cbe0(&puStack_88,piVar27 + 0x50);
        uVar15 = FUN_140c6e4f0(param_2,&ppuStack_a8);
        FUN_140b51a40(uVar14,uVar15,uVar17);
      }
    }
    cVar4 = FUN_140c718a0(param_2);
    if ((((cVar4 != '\0') && (uVar25 = uVar24 + 1, piVar27[1] != 0x26)) && (piVar27[0x16] == 4)) &&
       (uVar10 = FUN_140df76e0(0), ((ulonglong)uVar10 / 200 & 1) != 0)) {
      uVar25 = uVar24 + 2;
    }
    if (((*piVar27 == 0x147e) && (cVar4 = FUN_140c718a0(param_2), cVar4 == '\0')) &&
       (*(int *)(param_2 + 0xa0) != 0)) {
      *(undefined4 *)(param_2 + 0xa0) = 0;
      uVar14 = FUN_140b3c030();
      ppuStack_b0 = &puStack_88;
      puStack_88 = (undefined8 *)0x0;
      uStack_80 = 0;
      uStack_78 = 0;
      uStack_70 = 0;
      puStack_88 = (undefined8 *)FUN_14061f3e0(0x20);
      uStack_78 = 0x10;
      uStack_70 = 0x1f;
      *puStack_88 = 0x63732f6f69647561;
      puStack_88[1] = 0x7661772e6d616572;
      *(undefined1 *)(puStack_88 + 2) = 0;
      uVar17 = FUN_140c6e4f0(param_2,&ppuStack_a8);
      FUN_140b51a40(uVar14,uVar17,&puStack_88);
    }
    break;
  case 0xc:
    if ((*(byte *)(param_2 + 0x52) & 0x40) != 0) {
      sVar7 = FUN_140c6d720(param_2);
      if (sVar7 == 0x111c) {
        uVar25 = uVar24 + 1;
        uVar10 = FUN_140df76e0(0);
        uVar19 = (ulonglong)uVar10 / 800;
        uVar10 = uVar10 + (int)uVar19 * -800;
        uVar14 = extraout_XMM0_Qa;
        if (uVar10 < 0x4b) {
          uVar25 = uVar24 + 2;
        }
        else {
          if (uVar10 < 0xaf) goto LAB_140a67280;
          if (uVar10 < 0xfa) {
            uVar25 = uVar24 + 2;
          }
        }
      }
      else {
        uVar10 = piVar27[0x59];
        uVar18 = FUN_140df76e0(0);
        uVar19 = (uVar18 & 0xffffffff) % (ulonglong)uVar10;
        uVar14 = extraout_XMM0_Qa_00;
        if (((uVar18 & 0xffffffff) / (ulonglong)uVar10 & 1) == 0) {
LAB_140a67280:
          uVar25 = uVar25 + 2;
        }
        else {
          uVar25 = uVar24 + 1;
        }
      }
      if ((*(longlong *)(piVar27 + 0x54) != 0) && ((*(ushort *)(param_2 + 0x52) & 0x200) == 0)) {
        uVar14 = FUN_140b3c030(uVar14,uVar19);
        lVar13 = FUN_140b3c390(uVar14);
        if (lVar13 != 0) {
          uVar14 = FUN_140b3c030();
          uVar14 = FUN_140b3c390(uVar14);
          uVar17 = FUN_140c6e4f0(param_2,&ppuStack_b0);
          fVar29 = (float)FUN_140af9880(uVar14,uVar17);
          if (fVar29 < *(float *)(param_1 + 0x290)) {
            *(float *)(param_1 + 0x290) = fVar29;
            FUN_140a4b360(param_1 + 0x270,piVar27 + 0x50);
          }
        }
      }
    }
    break;
  case 0x15:
    uVar10 = piVar27[0x59];
    uVar19 = FUN_140df76e0(0);
    if (((uVar19 & 0xffffffff) / (ulonglong)uVar10 & 1) != 0) {
      uVar25 = uVar24 + 1;
    }
    goto LAB_140a667de;
  case 0x1b:
    if ((*(byte *)(param_2 + 0x52) & 0x40) != 0) {
      uVar25 = piVar27[0x59];
      uVar19 = FUN_140df76e0(0);
      if (((uVar19 & 0xffffffff) / (ulonglong)uVar25 & 1) != 0) {
        uVar25 = uVar24 + 1;
        goto LAB_140a667de;
      }
LAB_140a66838:
      uVar25 = uVar24 + 2;
      goto LAB_140a667de;
    }
    break;
  case 0x1f:
  case 0x20:
  case 0x27:
    sVar7 = FUN_140c6d720(param_2);
    if (sVar7 == 0x1262) {
      uVar14 = FUN_140b3c030();
      lVar13 = FUN_140b3c390(uVar14);
      if (lVar13 != 0) {
        uVar14 = FUN_140b3c030();
        lVar13 = FUN_140b3c390(uVar14);
        bVar28 = *(char *)(lVar13 + 800) == '\0';
LAB_140a66bd0:
        if (!bVar28) {
          if ((*(byte *)(param_2 + 0x52) & 0x40) == 0) {
            uVar25 = uVar24 + 1;
          }
          goto LAB_140a667de;
        }
      }
    }
    else {
      sVar7 = FUN_140c6d720(param_2);
      if (sVar7 == 0x1266) {
        uVar14 = FUN_140b3c030();
        lVar13 = FUN_140b3c390(uVar14);
        if (lVar13 != 0) {
          uVar14 = FUN_140b3c030();
          lVar13 = FUN_140b3c390(uVar14);
          bVar28 = *(char *)(lVar13 + 0x321) == '\0';
          goto LAB_140a66bd0;
        }
      }
      else {
        sVar7 = FUN_140c6d720(param_2);
        if (sVar7 != 0x1288) {
          if ((*(byte *)(param_2 + 0x52) & 0x40) != 0) {
            iVar11 = piVar27[0x19];
            if (((iVar11 == 3) || (iVar11 == 7)) || (iVar11 == 10)) {
              uVar24 = uVar24 + *(int *)(lStack_b8 + 0x68);
            }
            else {
              uVar24 = uVar24 + 1;
            }
            uVar25 = uVar24;
            if (piVar27[0x16] == 4) goto LAB_140a66ca9;
          }
          break;
        }
        uVar14 = FUN_140b3c030();
        lVar13 = FUN_140b3c390(uVar14);
        if (lVar13 != 0) {
          uVar14 = FUN_140b3c030();
          lVar13 = FUN_140b3c390(uVar14);
          bVar28 = *(char *)(lVar13 + 0x322) == '\0';
          goto LAB_140a66bd0;
        }
      }
    }
  case 0x21:
  case 0x2f:
  case 0x30:
  case 0x4b:
  case 0x6e:
  case 0x77:
    if ((*(byte *)(param_2 + 0x52) & 0x40) != 0) {
      uVar25 = uVar24 + 1;
    }
    goto LAB_140a667de;
  case 0x24:
    cVar4 = FUN_140c718a0(param_2);
    if (cVar4 == '\0') {
      if (((*(longlong *)(param_2 + 0x78) != 0) &&
          (uVar25 = uVar24 + *(byte *)(*(longlong *)(param_2 + 0x78) + 0x78),
          (*(byte *)(param_2 + 0x52) & 0x40) != 0)) &&
         (FUN_140c734c0(param_2,0x40), (*(ushort *)(param_2 + 0x52) & 0x200) == 0)) {
        uVar14 = FUN_140b3c030();
        ppuStack_b0 = &puStack_88;
        uVar17 = FUN_14062cbe0(&puStack_88,piVar27 + 0x50);
LAB_140a669d8:
        uVar15 = FUN_140c6e4f0(param_2,&ppuStack_a8);
        FUN_140b51a40(uVar14,uVar15,uVar17);
      }
    }
    else {
      iVar11 = FUN_140c6c560(param_2);
      iVar11 = iVar11 / 400;
      uVar25 = uVar24 + iVar11 + (iVar11 / 6 + (iVar11 >> 0x1f) +
                                 (int)(((longlong)iVar11 / 6 + ((longlong)iVar11 >> 0x3f) &
                                       0xffffffffU) >> 0x1f)) * -6;
      uVar14 = FUN_140991290();
      uVar8 = FUN_140df73c0(uVar14);
      uVar24 = FUN_140df76e0(uVar8);
      if (_DAT_142350d64 < uVar24) {
        if ((*(ushort *)(param_2 + 0x52) & 0x200) == 0) {
          uVar14 = FUN_140b3c030();
          ppuStack_b0 = &puStack_88;
          puStack_88 = (undefined8 *)0x0;
          uStack_80 = 0;
          uStack_78 = 0;
          uStack_70 = 0;
          puStack_88 = (undefined8 *)FUN_14061f3e0(0x20);
          uStack_78 = 0x12;
          uStack_70 = 0x1f;
          *puStack_88 = 0x72642f6f69647561;
          puStack_88[1] = 0x772e6b6369745f79;
          *(undefined2 *)(puStack_88 + 2) = 0x7661;
          *(undefined1 *)((longlong)puStack_88 + 0x12) = 0;
          uVar17 = FUN_140c6e4f0(param_2,&ppuStack_a8);
          FUN_140b51a40(uVar14,uVar17,&puStack_88);
        }
        uVar14 = FUN_140991290();
        uVar8 = FUN_140df73c0(uVar14);
        iVar11 = FUN_140df76e0(uVar8);
        _DAT_142350d64 = iVar11 + 400;
      }
    }
    break;
  case 0x29:
  case 0x51:
  case 0x59:
  case 0x86:
    sVar7 = FUN_140c6d720(param_2);
    if ((sVar7 == 0x1746) || (sVar7 = FUN_140c6d720(param_2), sVar7 == 0x274a)) {
      if ((*(byte *)(param_2 + 0x52) & 0x40) != 0) goto LAB_140a66b0d;
    }
    else {
      uVar10 = piVar27[0x59];
      uVar5 = FUN_14148dd80(*(undefined8 *)(param_1 + 8));
      if ((uVar5 == uVar10) ||
         ((sVar7 = FUN_14148dd80(*(undefined8 *)(param_1 + 8)), sVar7 == 0 && (piVar27[0x59] == 4)))
         ) {
LAB_140a66b0d:
        uVar10 = FUN_140df76e0(0);
        uVar25 = uVar24 + 1;
        if (((ulonglong)uVar10 / 300 & 1) != 0) {
          uVar25 = uVar24 + 2;
        }
        goto LAB_140a667de;
      }
    }
    break;
  case 0x2b:
    if (*(int *)(param_1 + 700) < 7) {
      FUN_140c734c0(param_2,0x40);
      uVar25 = uVar24 + *(int *)(param_1 + 700);
    }
    else {
      uVar25 = uVar24 + 7;
      uVar10 = piVar27[0x59];
      uVar19 = FUN_140df76e0(0);
      if (((uVar19 & 0xffffffff) / (ulonglong)uVar10 & 1) != 0) {
        uVar25 = uVar24 + 8;
      }
      if ((*(byte *)(param_2 + 0x52) & 0x40) == 0) {
        FUN_140c744e0(param_2,0x40);
        uVar14 = FUN_140b3c030();
        ppuStack_b0 = &puStack_88;
        uVar17 = FUN_14062cbe0(&puStack_88,piVar27 + 0x50);
        goto LAB_140a669d8;
      }
    }
    break;
  case 0x2d:
    sVar7 = FUN_140c6d720(param_2);
    if (sVar7 == 0x1268) {
      if ((*(ushort *)(param_2 + 0x52) & 0x40) == 0) {
        uVar24 = uVar24 + 2;
      }
      uVar25 = FUN_140df76e0(0);
      uVar25 = uVar25 / 400 & 1;
      goto LAB_140a667d8;
    }
    if ((*(ushort *)(param_2 + 0x52) & 0x40) != 0) {
      sVar7 = FUN_140c6d720(param_2);
      if (sVar7 != 0xebc) {
        uVar25 = uVar24 + 1;
      }
      goto LAB_140a667de;
    }
    break;
  case 0x2e:
    if ((*(byte *)(param_2 + 0x52) & 0x40) != 0) {
      uVar24 = uVar24 + 2;
    }
    uVar10 = FUN_140df76e0(0);
    uVar25 = uVar24 + 1;
    if (((ulonglong)uVar10 / 500 & 1) == 0) {
      uVar25 = uVar24;
    }
    break;
  case 0x3e:
    lVar13 = FUN_1409911f0();
    if (0x1d < *(int *)(lVar13 + 0xda0)) {
      if ((*(byte *)(param_2 + 0x52) & 0x40) == 0) {
        return uVar24 + 1;
      }
      return uVar24;
    }
    break;
  case 0x41:
    if (*(longlong *)(param_2 + 0x78) != 0) {
      uVar10 = FUN_140c83e10();
      if (0x1517f < uVar10) {
        uVar25 = uVar24 + 1;
      }
      goto LAB_140a667de;
    }
    break;
  case 0x46:
    if ((*(byte *)(param_2 + 0x52) & 0x40) != 0) {
      cVar4 = FUN_140c6c460(param_2);
      uVar25 = uVar24 + 1;
      if (cVar4 != '\0') {
        FUN_140c734c0(param_2,0x40);
      }
    }
    break;
  case 0x52:
    cVar4 = FUN_140c718a0(param_2);
    if (cVar4 != '\0') {
      uVar25 = uVar24 + 1;
    }
    goto LAB_140a667de;
  case 0x5a:
    if ((*(byte *)(param_2 + 0x52) & 0x40) != 0) {
      uVar25 = uVar24 + 0x10;
    }
    goto LAB_140a667de;
  case 0x5b:
    if ((*(longlong *)(param_2 + 0x78) != 0) && ((*(byte *)(param_2 + 0x52) & 0x40) != 0)) {
      iVar11 = FUN_140c83e10();
      if (iVar11 != 0) {
        uVar25 = FUN_140df76e0(0);
        if (((ulonglong)uVar25 / 500 & 1) != 0) {
          uVar25 = uVar24 + 1;
          goto LAB_140a667de;
        }
        goto LAB_140a66838;
      }
      uVar25 = uVar24 + 3;
    }
    break;
  case 0x5c:
    uVar25 = FUN_140df76e0(0);
    uVar25 = uVar25 / 200 & 3;
LAB_140a667d8:
    uVar25 = uVar24 + uVar25;
    break;
  case 0x5d:
    if (*piVar27 == 0x1f54) {
      if ((*(byte *)(param_2 + 0x52) & 0x40) != 0) {
        uVar25 = FUN_140df76e0(0);
        uVar25 = uVar25 / 500;
        goto LAB_140a667d3;
      }
    }
    else {
      iVar11 = FUN_140c6c560(param_2);
      if (iVar11 < 0x3b7) {
        iVar11 = FUN_140c6c560(param_2);
        if (iVar11 < 0x191) {
          iVar11 = FUN_140c6c560(param_2);
          if (0 < iVar11) {
            uVar25 = uVar24 + 1;
          }
          goto LAB_140a667de;
        }
        uVar25 = uVar24 + 2;
      }
      else {
        uVar25 = uVar24 + 1;
      }
    }
    break;
  case 0x5e:
    if ((*(byte *)(param_2 + 0x52) & 0x40) == 0) {
LAB_140a66ca9:
      uVar25 = piVar27[0x59];
      uVar19 = FUN_140df76e0(0);
      uVar25 = uVar24 + ((uint)((uVar19 & 0xffffffff) / (ulonglong)uVar25) & 1);
    }
    else {
      uVar25 = uVar24 + 2;
    }
    break;
  case 0x5f:
    if ((*(byte *)(param_2 + 0x52) & 0x40) != 0) {
      uVar25 = FUN_140df76e0(0);
      uVar25 = uVar25 / 200;
LAB_140a667d3:
      uVar25 = (uVar25 & 1) + 1;
      goto LAB_140a667d8;
    }
    break;
  case 0x60:
    if ((*(byte *)(param_2 + 0x52) & 0x40) == 0) {
      lVar13 = *(longlong *)(param_2 + 0x78);
      if ((lVar13 != 0) && (*(int *)(lVar13 + 0xc) != 0)) {
        if (*(int *)(lVar13 + 0x7c) != *(int *)(lVar13 + 0xc)) goto LAB_140a667de;
        goto LAB_140a66838;
      }
    }
    else {
      uVar25 = uVar24 + 1;
    }
    break;
  case 0x62:
    if ((*(longlong *)(param_2 + 0x78) != 0) && (0 < *(int *)(*(longlong *)(param_2 + 0x78) + 0x7c))
       ) {
      uVar25 = uVar24 + 1;
      uVar14 = FUN_140b3c030();
      lVar13 = FUN_140b3c390(uVar14);
      if (lVar13 != 0) {
        uVar14 = FUN_140b3c030();
        uVar14 = FUN_140b3c390(uVar14);
        uVar17 = FUN_140c6e4f0(param_2,&ppuStack_b0);
        fVar29 = (float)FUN_140af9880(uVar14,uVar17);
        if (fVar29 < *(float *)(param_1 + 0x290)) {
          *(float *)(param_1 + 0x290) = fVar29;
          FUN_140a4b360(param_1 + 0x270,piVar27 + 0x50);
        }
      }
    }
    break;
  case 0x7a:
    uVar14 = FUN_140b3c030();
    lVar13 = FUN_140b3c390(uVar14);
    if ((*(byte *)(param_2 + 0x52) & 0x40) == 0) {
      if ((*(byte *)(piVar27 + 0xcf) & 0x20) != 0) {
        uStack_80 = 0;
        uStack_78 = 1;
        uStack_70 = 0xf;
        puStack_88 = (undefined8 *)0x7c;
        FUN_1412c44a0(&lStack_a0,piVar27 + 0xd8,&puStack_88);
        if (0xf < uStack_70) {
          if ((0xfff < uStack_70 + 1) &&
             (0x1f < (ulonglong)((longlong)puStack_88 + (-8 - puStack_88[-1])))) {
            uStack_c8 = 0;
                    /* WARNING: Subroutine does not return */
            FUN_1417c8738(0,0,0,0);
          }
          thunk_FUN_141833360();
        }
        uStack_78 = 0;
        uStack_70 = 0xf;
        puStack_88 = (undefined8 *)((ulonglong)puStack_88 & 0xffffffffffffff00);
        if (lStack_a0 != lStack_98) {
          uVar25 = (int)(lStack_98 - lStack_a0 >> 5) - 1;
          if ((*(byte *)(piVar27 + 0xcf) & 2) != 0) {
            uVar25 = uVar25 * 2 - 1;
          }
          uVar10 = piVar27[0x59];
          uVar14 = FUN_140991290();
          uVar8 = FUN_140df73c0(uVar14);
          uVar19 = FUN_140df76e0(uVar8);
          uVar19 = ((uVar19 & 0xffffffff) / (ulonglong)uVar10) % (ulonglong)uVar25;
          lVar13 = lStack_98 - lStack_a0 >> 5;
          if (lVar13 - 1U <= uVar19) {
            iVar11 = (int)lVar13;
            uVar19 = (ulonglong)((iVar11 - (int)(uVar19 % (ulonglong)(iVar11 - 1))) - 3);
          }
          uStack_80 = 0;
          uStack_78 = 1;
          uStack_70 = 0xf;
          puStack_88 = (undefined8 *)0x2c;
          FUN_1412c44a0(&puStack_68,uVar19 * 0x20 + lStack_a0,&puStack_88);
          if (0xf < uStack_70) {
            if ((0xfff < uStack_70 + 1) &&
               (0x1f < (ulonglong)((longlong)puStack_88 + (-8 - puStack_88[-1])))) {
              uStack_c8 = 0;
                    /* WARNING: Subroutine does not return */
              FUN_1417c8738(0,0,0,0);
            }
            thunk_FUN_141833360();
          }
          if (1 < (ulonglong)((longlong)puStack_60 - (longlong)puStack_68 >> 5)) {
            puVar26 = puStack_68;
            if (0xf < (ulonglong)puStack_68[3]) {
              puVar26 = (undefined8 *)*puStack_68;
            }
            puVar22 = puStack_68 + 4;
            if (0xf < (ulonglong)puStack_68[7]) {
              puVar22 = (undefined8 *)*puVar22;
            }
            iVar11 = *(int *)(lStack_b8 + 0x68);
            iVar12 = FUN_1417f105c(puVar22);
            iVar9 = FUN_1417f105c(puVar26);
            uVar24 = iVar12 * iVar11 + iVar9;
          }
          puVar26 = puStack_68;
          if (puStack_68 != (undefined8 *)0x0) {
            for (; puVar26 != puStack_60; puVar26 = puVar26 + 4) {
              FUN_140654290(puVar26);
            }
            puVar26 = puStack_68;
            if ((0xfff < (lStack_58 - (longlong)puStack_68 & 0xffffffffffffffe0U)) &&
               (puVar26 = (undefined8 *)puStack_68[-1],
               0x1f < (ulonglong)((longlong)puStack_68 + (-8 - (longlong)puVar26)))) {
              uStack_c8 = 0;
                    /* WARNING: Subroutine does not return */
              FUN_1417c8738(0,0,0,0);
            }
            thunk_FUN_141833360(puVar26);
          }
        }
        uVar25 = uVar24;
        lVar13 = lStack_a0;
        if (lStack_a0 != 0) {
          for (; lVar13 != lStack_98; lVar13 = lVar13 + 0x20) {
            FUN_140654290(lVar13);
          }
          lVar13 = lStack_a0;
          if ((0xfff < (lStack_90 - lStack_a0 & 0xffffffffffffffe0U)) &&
             (lVar13 = *(longlong *)(lStack_a0 + -8), 0x1f < (lStack_a0 - lVar13) - 8U)) {
            uStack_c8 = 0;
                    /* WARNING: Subroutine does not return */
            FUN_1417c8738(0,0,0,0);
          }
          thunk_FUN_141833360(lVar13);
        }
      }
    }
    else {
      if ((piVar27[0x19] != 1) || ((*(byte *)(piVar27 + 0xcf) & 1) == 0)) {
        uVar25 = piVar27[0x59];
        uVar19 = FUN_140df76e0(0);
        if (((uVar19 & 0xffffffff) / (ulonglong)uVar25 & 1) == 0) {
          uVar24 = uVar24 + 2;
        }
        else {
          uVar24 = uVar24 + 1;
        }
      }
      if (((*(longlong *)(piVar27 + 0x54) != 0) && ((*(ushort *)(param_2 + 0x52) & 0x200) == 0)) &&
         (lVar13 != 0)) {
        uVar14 = FUN_140c6e4f0(param_2,&ppuStack_b0);
        fVar29 = (float)FUN_140af9880(lVar13,uVar14);
        if (fVar29 < *(float *)(param_1 + 0x290)) {
          *(float *)(param_1 + 0x290) = fVar29;
          plVar21 = (longlong *)(piVar27 + 0x50);
          if ((longlong *)(param_1 + 0x270) != plVar21) {
            if (0xf < *(ulonglong *)(piVar27 + 0x56)) {
              plVar21 = (longlong *)*plVar21;
            }
            FUN_1406544f0(param_1 + 0x270,plVar21,*(undefined8 *)(piVar27 + 0x54));
          }
        }
      }
      uVar25 = uVar24;
      if ((*piVar27 == 0x29ba) && (*(int *)(param_2 + 0xa0) != 0)) {
        *(undefined4 *)(param_2 + 0xa0) = 0;
        uVar14 = FUN_140c6c510(param_2,&ppuStack_b0);
        uStack_c8 = uStack_c8 & 0xffffffffffffff00;
        FUN_140fa95c0(param_1 + 400,0x2a0,uVar14,0);
        uVar14 = FUN_140c6c510(param_2,&ppuStack_b0);
        uStack_c8 = uStack_c8 & 0xffffffffffffff00;
        FUN_140fa95c0(param_1 + 400,0x2a1,uVar14,0);
      }
    }
  }
switchD_140a667b7_caseD_4:
LAB_140a667de:
  lVar13 = lStack_b8;
  if ((piVar27[1] != 0x26) || (fVar29 = (float)FUN_140c6ce20(param_2), fVar29 < 1.0)) {
    iVar11 = piVar27[0x16];
    if (iVar11 == 0x2a) {
      if ((*(byte *)(param_2 + 0x52) & 0x40) != 0) {
        uVar25 = uVar25 + 1;
      }
    }
    else if ((((iVar11 == 4) || (iVar11 == 10)) && (iVar11 = piVar27[1], iVar11 != 0xb)) &&
            (iVar11 != 0x27)) {
      iVar12 = piVar27[0x19];
      if (((iVar12 == 4) || (iVar12 - 7U < 4)) || (iVar12 == 3)) {
        iVar11 = *(int *)(lVar13 + 0x68);
        uVar24 = piVar27[0x59];
        uVar19 = FUN_140df76e0(0);
        uVar25 = uVar25 + ((uint)((uVar19 & 0xffffffff) / (ulonglong)uVar24) & 1) * iVar11;
      }
      else if (iVar12 == 5) {
        iVar11 = *(int *)(lVar13 + 0x68);
        uVar24 = piVar27[0x59];
        uVar19 = FUN_140df76e0(0);
        uVar25 = uVar25 + ((uint)((uVar19 & 0xffffffff) / (ulonglong)uVar24) & 1) * iVar11 * 2;
      }
      else {
        if (((iVar11 == 0x71) && (*(longlong *)(param_2 + 0x78) != 0)) &&
           (0 < *(int *)(*(longlong *)(param_2 + 0x78) + 0x7c))) {
          uVar25 = uVar25 + 2;
        }
        uVar24 = piVar27[0x59];
        uVar19 = FUN_140df76e0(0);
        uVar25 = uVar25 + ((uint)((uVar19 & 0xffffffff) / (ulonglong)uVar24) & 1);
      }
    }
  }
  else {
    cVar4 = FUN_140c718a0(param_2);
    if (cVar4 == '\0') {
      uVar25 = uVar25 + 2;
    }
  }
  return uVar25;
}

