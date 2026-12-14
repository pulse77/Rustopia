/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1402508f8(longlong param_1)

{
  ushort uVar1;
  ulonglong uVar2;
  char cVar3;
  short sVar4;
  undefined4 uVar5;
  uint uVar6;
  int iVar7;
  int iVar8;
  int iVar9;
  undefined8 uVar10;
  longlong lVar11;
  longlong lVar12;
  longlong lVar13;
  undefined8 *puVar14;
  ulonglong uVar15;
  ulonglong uVar16;
  float fVar17;
  undefined1 auStack_a8 [32];
  float local_88;
  float local_84;
  float local_80;
  float local_7c;
  float local_78;
  float local_74;
  float local_68;
  float local_64;
  undefined8 local_58 [3];
  ulonglong local_40;
  ulonglong local_38;
  
  local_38 = DAT_1403fff60 ^ (ulonglong)auStack_a8;
  fVar17 = DAT_14040b7b0 + 127562.0;
  uVar15 = 0;
  iVar8 = 0;
  DAT_14040b7b0 = fVar17;
  *(undefined4 *)(param_1 + 0x19e4) = 0;
  FUN_140255c84(fVar17,&local_88);
  local_78 = (local_80 - local_88) * 0.5 + local_88;
  local_74 = (local_7c - local_84) * 0.5 + local_84;
  uVar10 = FUN_1401b4bb8();
  lVar11 = FUN_14029f384(uVar10,&local_78);
  local_68 = (local_80 - local_88) * 0.5 + local_88;
  local_64 = ((local_7c - local_84) * 0.5 - (local_7c - local_84)) + local_84;
  uVar10 = FUN_1401b4bb8();
  lVar12 = FUN_14029f384(uVar10,&local_68);
  if (lVar11 == 0) {
    return;
  }
  if (lVar12 == 0) {
    return;
  }
  if (((((*(int *)(lVar11 + 0x14) == 3) || (*(int *)(lVar11 + 0x14) == 6)) ||
       (sVar4 = FUN_140292ca0(lVar11), sVar4 == 0x12e2)) ||
      ((sVar4 = FUN_140292ca0(lVar11), sVar4 == 0x12e4 ||
       (sVar4 = FUN_140292ca0(lVar11), sVar4 == 0x12e6)))) || (*(int *)(lVar11 + 0x14) == 0xb)) {
    if (DAT_14040b7b0 < 199.265) {
      DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
    }
    lVar13 = FUN_1400a6e70();
    cVar3 = FUN_14028e780(lVar11,*(undefined4 *)(param_1 + 0x1e4),*(undefined8 *)(lVar13 + 0x128),0)
    ;
    if (cVar3 == '\0') {
      if (DAT_14040b7b0 < 36.6253) {
        DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
      }
      *(undefined1 *)(lVar11 + 0x4c) = 1;
      DAT_14040b7b0 = DAT_14040b7b0 + 285546.0;
    }
  }
  sVar4 = FUN_140292ca0(lVar11);
  if (sVar4 != 0x125a) {
    sVar4 = FUN_140292ca0(lVar11);
    if (sVar4 == 0x1476) {
      uVar16 = 0;
      while( true ) {
        lVar13 = FUN_1400a6e70();
        lVar13 = FUN_1401b58e4(*(undefined8 *)(lVar13 + 0x128),local_58);
        uVar2 = *(ulonglong *)(lVar13 + 0x10);
        if (0xf < local_40) {
          FUN_140004184(local_58[0],local_40 + 1,1);
        }
        if (uVar2 <= uVar15) break;
        iVar8 = FUN_1402d3d58();
        if (iVar8 % 100 == 0x26) {
          DAT_14040b7b0 = DAT_14040b7b0 + (float)(int)DAT_14040b7a8;
        }
        lVar13 = FUN_1400a6e70();
        puVar14 = (undefined8 *)FUN_1401b58e4(*(undefined8 *)(lVar13 + 0x128),local_58);
        if (0xf < (ulonglong)puVar14[3]) {
          puVar14 = (undefined8 *)*puVar14;
        }
        uVar16 = (ulonglong)(byte)((char)uVar16 + *(char *)((longlong)puVar14 + uVar15));
        if (0xf < local_40) {
          FUN_140004184(local_58[0],local_40 + 1,1);
        }
        uVar15 = (ulonglong)((int)uVar15 + 1);
      }
      *(int *)(param_1 + 0x19e4) = (int)uVar16 + (int)(uVar16 / 3) * -3 + 1;
      uVar10 = FUN_1400a2050();
      uVar5 = FUN_1400077e8(uVar10);
      uVar6 = FUN_140008a88(uVar5);
      if (uVar6 < *(uint *)(lVar11 + 0x3c)) {
        uVar10 = FUN_1400a2050();
        uVar5 = FUN_1400077e8(uVar10);
        iVar8 = FUN_140008a88(uVar5);
        iVar8 = *(int *)(lVar11 + 0x3c) - iVar8;
      }
      else {
        iVar8 = 0;
      }
      iVar9 = 0;
      if (iVar8 == 0) {
LAB_140250c2b:
        uVar10 = 3000;
      }
      else {
        uVar10 = FUN_1400a2050();
        uVar5 = FUN_1400077e8(uVar10);
        uVar6 = FUN_140008a88(uVar5);
        iVar8 = 0;
        if (uVar6 < *(uint *)(lVar11 + 0x3c)) {
          uVar10 = FUN_1400a2050();
          uVar5 = FUN_1400077e8(uVar10);
          iVar9 = FUN_140008a88(uVar5);
          iVar9 = *(int *)(lVar11 + 0x3c) - iVar9;
        }
        if (0x5db < iVar9) goto LAB_140251149;
        uVar10 = FUN_1400a2050();
        uVar5 = FUN_1400077e8(uVar10);
        uVar6 = FUN_140008a88(uVar5);
        iVar9 = iVar8;
        if (uVar6 < *(uint *)(lVar11 + 0x3c)) {
          uVar10 = FUN_1400a2050();
          uVar5 = FUN_1400077e8(uVar10);
          iVar9 = FUN_140008a88(uVar5);
          iVar9 = *(int *)(lVar11 + 0x3c) - iVar9;
        }
        if (iVar9 < 0x3e9) goto LAB_140251149;
        if ((*(short *)(param_1 + 0x34a) != 0x1472) && (*(longlong *)(param_1 + 0x1c8) == 0)) {
          FUN_140246e7c(param_1,lVar11);
          iVar8 = FUN_1402d3d58();
          if (iVar8 % 100 == 0x40) {
            DAT_14040b7b0 = DAT_14040b7b0 + (float)(int)DAT_14040b7a8;
          }
          goto LAB_140251149;
        }
        uVar10 = FUN_1400a2050();
        uVar5 = FUN_1400077e8(uVar10);
        uVar6 = FUN_140008a88(uVar5);
        if (uVar6 < *(uint *)(lVar11 + 0x3c)) {
          uVar10 = FUN_1400a2050();
          uVar5 = FUN_1400077e8(uVar10);
          iVar8 = FUN_140008a88(uVar5);
          iVar8 = *(int *)(lVar11 + 0x3c) - iVar8;
        }
        if (0x3fc < iVar8) goto LAB_140251149;
LAB_14025113f:
        uVar10 = 0x5dc;
      }
LAB_140251141:
      FUN_140292ab0(lVar11,uVar10);
      goto LAB_140251149;
    }
    sVar4 = FUN_140292ca0(lVar11);
    if (sVar4 != 0x1622) {
      sVar4 = FUN_140292ca0(lVar11);
      if (((sVar4 != 0x1902) && (sVar4 = FUN_140292ca0(lVar11), sVar4 != 0x1bcc)) &&
         ((sVar4 = FUN_140292ca0(lVar11), sVar4 != 0x214e &&
          (sVar4 = FUN_140292ca0(lVar11), sVar4 != 0x2208)))) {
        sVar4 = FUN_140292ca0(lVar11);
        if (sVar4 == 0x1478) {
          uVar10 = FUN_1400a2050();
          uVar5 = FUN_1400077e8(uVar10);
          uVar6 = FUN_140008a88(uVar5);
          if (uVar6 < *(uint *)(lVar11 + 0x3c)) {
            uVar10 = FUN_1400a2050();
            uVar5 = FUN_1400077e8(uVar10);
            iVar8 = FUN_140008a88(uVar5);
            iVar8 = *(int *)(lVar11 + 0x3c) - iVar8;
          }
          if (iVar8 == 0) {
            FUN_140292ab0(lVar11,3000);
            DAT_14040b7ac = DAT_14040b7ac + 1;
          }
        }
        goto LAB_140251149;
      }
      DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
      uVar16 = uVar15;
      while( true ) {
        lVar13 = FUN_1400a6e70();
        lVar13 = FUN_1401b58e4(*(undefined8 *)(lVar13 + 0x128),local_58);
        uVar2 = *(ulonglong *)(lVar13 + 0x10);
        if (0xf < local_40) {
          FUN_140004184(local_58[0],local_40 + 1,1);
        }
        if (uVar2 <= uVar16) break;
        lVar13 = FUN_1400a6e70();
        FUN_1401b58e4(*(undefined8 *)(lVar13 + 0x128),local_58);
        if (0xf < local_40) {
          FUN_140004184(local_58[0],local_40 + 1,1);
        }
        uVar16 = (ulonglong)((int)uVar16 + 1);
      }
      uVar10 = FUN_1400a2050();
      uVar5 = FUN_1400077e8(uVar10);
      uVar6 = FUN_140008a88(uVar5);
      uVar16 = uVar15;
      if (uVar6 < *(uint *)(lVar11 + 0x3c)) {
        uVar10 = FUN_1400a2050();
        uVar5 = FUN_1400077e8(uVar10);
        iVar9 = FUN_140008a88(uVar5);
        uVar16 = (ulonglong)(uint)(*(int *)(lVar11 + 0x3c) - iVar9);
      }
      if ((int)uVar16 != 0) {
        uVar10 = FUN_1400a2050();
        uVar5 = FUN_1400077e8(uVar10);
        uVar6 = FUN_140008a88(uVar5);
        uVar16 = uVar15;
        if (uVar6 < *(uint *)(lVar11 + 0x3c)) {
          uVar10 = FUN_1400a2050();
          uVar5 = FUN_1400077e8(uVar10);
          iVar9 = FUN_140008a88(uVar5);
          uVar16 = (ulonglong)(uint)(*(int *)(lVar11 + 0x3c) - iVar9);
        }
        if (0x5db < (int)uVar16) goto LAB_140251149;
        uVar10 = FUN_1400a2050();
        uVar5 = FUN_1400077e8(uVar10);
        uVar6 = FUN_140008a88(uVar5);
        if (uVar6 < *(uint *)(lVar11 + 0x3c)) {
          uVar10 = FUN_1400a2050();
          uVar5 = FUN_1400077e8(uVar10);
          iVar9 = FUN_140008a88(uVar5);
          uVar15 = (ulonglong)(uint)(*(int *)(lVar11 + 0x3c) - iVar9);
        }
        if ((int)uVar15 < 0x3e9) goto LAB_140251149;
        if (*(longlong *)(param_1 + 0x1c8) == 0) goto LAB_1402510dc;
        uVar10 = FUN_1400a2050();
        uVar5 = FUN_1400077e8(uVar10);
        uVar6 = FUN_140008a88(uVar5);
        if (uVar6 < *(uint *)(lVar11 + 0x3c)) {
          uVar10 = FUN_1400a2050();
          uVar5 = FUN_1400077e8(uVar10);
          iVar8 = FUN_140008a88(uVar5);
          iVar8 = *(int *)(lVar11 + 0x3c) - iVar8;
        }
        if (0x3fc < iVar8) goto LAB_140251149;
        DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
        goto LAB_14025113f;
      }
      DAT_14040b7ac = DAT_14040b7ac + 1;
      goto LAB_140250c2b;
    }
    uVar10 = FUN_1400a2050();
    uVar5 = FUN_1400077e8(uVar10);
    uVar6 = FUN_140008a88(uVar5);
    uVar16 = uVar15;
    if (uVar6 < *(uint *)(lVar11 + 0x3c)) {
      uVar10 = FUN_1400a2050();
      uVar5 = FUN_1400077e8(uVar10);
      iVar9 = FUN_140008a88(uVar5);
      uVar16 = (ulonglong)(uint)(*(int *)(lVar11 + 0x3c) - iVar9);
    }
    if ((int)uVar16 != 0) {
      uVar10 = FUN_1400a2050();
      uVar5 = FUN_1400077e8(uVar10);
      uVar6 = FUN_140008a88(uVar5);
      uVar16 = uVar15;
      if (uVar6 < *(uint *)(lVar11 + 0x3c)) {
        uVar10 = FUN_1400a2050();
        uVar5 = FUN_1400077e8(uVar10);
        iVar9 = FUN_140008a88(uVar5);
        uVar16 = (ulonglong)(uint)(*(int *)(lVar11 + 0x3c) - iVar9);
      }
      if (1999 < (int)uVar16) goto LAB_140251149;
      uVar10 = FUN_1400a2050();
      uVar5 = FUN_1400077e8(uVar10);
      uVar6 = FUN_140008a88(uVar5);
      if (uVar6 < *(uint *)(lVar11 + 0x3c)) {
        uVar10 = FUN_1400a2050();
        uVar5 = FUN_1400077e8(uVar10);
        iVar9 = FUN_140008a88(uVar5);
        uVar15 = (ulonglong)(uint)(*(int *)(lVar11 + 0x3c) - iVar9);
      }
      if ((int)uVar15 < 0x3e9) goto LAB_140251149;
      if (*(longlong *)(param_1 + 0x1c8) == 0) {
LAB_1402510dc:
        FUN_140246e7c(param_1,lVar11);
        goto LAB_140251149;
      }
      uVar10 = FUN_1400a2050();
      uVar5 = FUN_1400077e8(uVar10);
      uVar6 = FUN_140008a88(uVar5);
      if (uVar6 < *(uint *)(lVar11 + 0x3c)) {
        uVar10 = FUN_1400a2050();
        uVar5 = FUN_1400077e8(uVar10);
        iVar8 = FUN_140008a88(uVar5);
        iVar8 = *(int *)(lVar11 + 0x3c) - iVar8;
      }
      if (0x3fc < iVar8) goto LAB_140251149;
      uVar10 = 0x5dc;
      goto LAB_140251141;
    }
    DAT_14040b7ac = DAT_14040b7ac + 1;
    FUN_140292ab0(lVar11,3000);
  }
  *(undefined1 *)(lVar11 + 0x4c) = 1;
LAB_140251149:
  iVar8 = 0;
  sVar4 = FUN_140292ca0(lVar12);
  iVar9 = 0;
  if (sVar4 == 0x1c76) {
    uVar10 = FUN_1400a2050();
    uVar5 = FUN_1400077e8(uVar10);
    uVar6 = FUN_140008a88(uVar5);
    iVar7 = iVar8;
    if (uVar6 < *(uint *)(lVar12 + 0x3c)) {
      uVar10 = FUN_1400a2050();
      uVar5 = FUN_1400077e8(uVar10);
      iVar7 = FUN_140008a88(uVar5);
      iVar7 = *(int *)(lVar12 + 0x3c) - iVar7;
    }
    if (iVar7 == 0) {
      FUN_140292ab0(lVar12,2000);
    }
    else {
      uVar10 = FUN_1400a2050();
      uVar5 = FUN_1400077e8(uVar10);
      uVar6 = FUN_140008a88(uVar5);
      iVar7 = iVar8;
      if (uVar6 < *(uint *)(lVar12 + 0x3c)) {
        uVar10 = FUN_1400a2050();
        uVar5 = FUN_1400077e8(uVar10);
        iVar7 = FUN_140008a88(uVar5);
        iVar7 = *(int *)(lVar12 + 0x3c) - iVar7;
      }
      if (iVar7 < 0x4e2) {
        uVar10 = FUN_1400a2050();
        uVar5 = FUN_1400077e8(uVar10);
        uVar6 = FUN_140008a88(uVar5);
        if (uVar6 < *(uint *)(lVar12 + 0x3c)) {
          uVar10 = FUN_1400a2050();
          uVar5 = FUN_1400077e8(uVar10);
          iVar8 = FUN_140008a88(uVar5);
          iVar8 = *(int *)(lVar12 + 0x3c) - iVar8;
        }
        if (0xfa < iVar8) {
          if (*(longlong *)(param_1 + 0x1c8) == 0) {
            FUN_140246e7c(param_1,lVar11);
          }
          else {
            uVar10 = FUN_1400a2050();
            uVar5 = FUN_1400077e8(uVar10);
            uVar6 = FUN_140008a88(uVar5);
            iVar8 = iVar9;
            if (uVar6 < *(uint *)(lVar12 + 0x3c)) {
              uVar10 = FUN_1400a2050();
              uVar5 = FUN_1400077e8(uVar10);
              iVar8 = FUN_140008a88(uVar5);
              iVar8 = *(int *)(lVar12 + 0x3c) - iVar8;
            }
            if ((iVar8 < 0x191) && (FUN_140292ab0(lVar12,0), DAT_14040b7b0 < 189.949)) {
              DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
            }
          }
        }
      }
    }
  }
  sVar4 = FUN_140292ca0(lVar12);
  if ((sVar4 == 0x1d64) && ((*(byte *)(lVar12 + 8) >> 6 & 1) != 0)) {
    uVar10 = FUN_1400a2050();
    uVar5 = FUN_1400077e8(uVar10);
    uVar6 = FUN_140008a88(uVar5);
    if (uVar6 < *(uint *)(lVar12 + 0x3c)) {
      uVar10 = FUN_1400a2050();
      uVar5 = FUN_1400077e8(uVar10);
      iVar9 = FUN_140008a88(uVar5);
      iVar9 = *(int *)(lVar12 + 0x3c) - iVar9;
    }
    if (iVar9 == 0) {
      FUN_140292ab0(lVar12,2000);
    }
  }
  if (*(short *)(lVar11 + 6) != 0) {
    DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
    uVar1 = *(ushort *)(lVar11 + 6);
    lVar12 = FUN_1400a20d8();
    lVar12 = (ulonglong)uVar1 * 0x378 + *(longlong *)(lVar12 + 8);
    if (*(int *)(lVar12 + 4) == 0x16) {
      if (*(int *)(lVar12 + 100) == 5) {
        if (*(longlong *)(param_1 + 0x1bc8) == lVar11) {
          return;
        }
      }
      else {
        DAT_14040b7ac = DAT_14040b7ac + 1;
      }
      *(undefined1 *)(lVar11 + 0x54) = 1;
    }
  }
  return;
}
