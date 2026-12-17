
void FUN_14024b4bc(longlong param_1)

{
  float fVar1;
  byte bVar2;
  undefined1 uVar3;
  ushort uVar4;
  char cVar5;
  short sVar6;
  undefined2 uVar7;
  undefined4 uVar8;
  uint uVar9;
  int iVar10;
  undefined8 uVar11;
  longlong lVar12;
  longlong lVar13;
  undefined4 *puVar14;
  longlong lVar15;
  float *pfVar16;
  undefined1 local_res10 [8];
  undefined1 local_res18 [8];
  undefined8 *in_stack_ffffffffffffff18;
  uint7 uVar17;
  float local_c8;
  float local_c4;
  float local_b8;
  float local_b4;
  float local_a8;
  float local_a4;
  float local_a0;
  float local_9c;
  undefined1 local_98 [16];
  undefined8 local_88;
  undefined8 local_80;
  undefined8 local_78;
  undefined8 uStack_70;
  undefined1 local_68;
  
  FUN_140255c84(param_1,&local_a8);
  local_c8 = (local_a0 - local_a8) * 0.5 + local_a8;
  local_c4 = (local_9c - local_a4) * 0.5 + local_a4;
  uVar11 = FUN_1401b4bb8();
  lVar12 = FUN_14029f384(uVar11,&local_c8);
  DAT_14040b7b0 = DAT_14040b7b0 + 209757.0;
  if (lVar12 == 0) {
    *(undefined1 *)(param_1 + 0x249) = 0;
    if (191.54 <= DAT_14040b7b0) {
      return;
    }
    DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
    return;
  }
  if (*(longlong *)(param_1 + 0x1bc8) != lVar12) {
    sVar6 = FUN_140292ca0(lVar12);
    if (sVar6 == 0x13ee) {
      lVar13 = FUN_1401b4b9c();
      uVar9 = (uint)((ulonglong)in_stack_ffffffffffffff18 >> 0x20);
      puVar14 = (undefined4 *)FUN_14028f920(lVar12,local_res10);
      lVar15 = FUN_14028f920(lVar12,local_res18);
      in_stack_ffffffffffffff18 = (undefined8 *)((ulonglong)uVar9 << 0x20);
      FUN_14019a410(lVar13 + 200,0x5b,*puVar14,*(float *)(lVar15 + 4) + 16.0,
                    in_stack_ffffffffffffff18,0x40800000,0x40a00000,0);
    }
    else {
      sVar6 = FUN_140292ca0(lVar12);
      if (sVar6 == 0x1b86) {
        pfVar16 = (float *)FUN_14028f920(lVar12,local_res10);
        lVar13 = FUN_14028f920(lVar12,local_res18);
        local_b8 = *pfVar16;
        local_b4 = *(float *)(lVar13 + 4);
        lVar13 = FUN_1401b4b9c();
        in_stack_ffffffffffffff18 =
             (undefined8 *)((ulonglong)in_stack_ffffffffffffff18 & 0xffffffffffffff00);
        FUN_14019c228(lVar13 + 200,0x5f,&local_b8,0,in_stack_ffffffffffffff18);
        DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
      }
      else {
        sVar6 = FUN_140292ca0(lVar12);
        if (sVar6 == 0x1f36) {
          DAT_14040b7ac = DAT_14040b7ac + 1;
          pfVar16 = (float *)FUN_14028f920(lVar12,local_res10);
          lVar13 = FUN_14028f920(lVar12,local_res18);
          local_b8 = *pfVar16;
          local_b4 = *(float *)(lVar13 + 4);
          lVar13 = FUN_1401b4b9c();
          uVar11 = 0xda;
        }
        else {
          sVar6 = FUN_140292ca0(lVar12);
          if (sVar6 != 0x1d14) goto LAB_14024b759;
          lVar13 = FUN_14028f920(lVar12,local_res10);
          fVar1 = *(float *)(lVar13 + 4);
          pfVar16 = (float *)FUN_14028f920(lVar12,local_res18);
          local_b8 = *pfVar16;
          local_b4 = fVar1 + 16.0;
          lVar13 = FUN_1401b4b9c();
          uVar11 = 0xa1;
        }
        in_stack_ffffffffffffff18 =
             (undefined8 *)((ulonglong)in_stack_ffffffffffffff18 & 0xffffffffffffff00);
        FUN_14019c228(lVar13 + 200,uVar11,&local_b8,0,in_stack_ffffffffffffff18);
      }
    }
  }
LAB_14024b759:
  *(longlong *)(param_1 + 0x1bc8) = lVar12;
  FUN_1402530d0(param_1,lVar12);
  bVar2 = *(byte *)(lVar12 + 0xb);
  uVar3 = *(undefined1 *)(lVar12 + 10);
  uVar11 = FUN_1401b4bb8();
  lVar13 = FUN_14029f354(uVar11,uVar3,bVar2 + 1);
  if (((lVar13 != 0) && (sVar6 = FUN_140292ca0(lVar13), sVar6 == 0x1500)) &&
     (*(longlong *)(param_1 + 0x1bd0) != lVar13)) {
    if (*(char *)(param_1 + 0x184) == '\0') goto LAB_14024b831;
    pfVar16 = (float *)FUN_14028f920(lVar13,local_res10);
    local_b4 = pfVar16[1] - 16.0;
    local_b8 = *pfVar16 + 0.0;
    lVar15 = FUN_1401b4b9c();
    in_stack_ffffffffffffff18 =
         (undefined8 *)((ulonglong)in_stack_ffffffffffffff18 & 0xffffffffffffff00);
    FUN_14019c228(lVar15 + 200,0x31,&local_b8,0,in_stack_ffffffffffffff18);
  }
  if (*(char *)(param_1 + 0x184) != '\0') {
    if (DAT_14040b7b0 < 143.671) {
      DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
    }
    *(longlong *)(param_1 + 0x1bd0) = lVar13;
  }
LAB_14024b831:
  if (lVar13 != 0) {
    uVar4 = *(ushort *)(lVar13 + 4);
    lVar15 = FUN_1400a20d8();
    if ((*(int *)((ulonglong)uVar4 * 0x378 + 0x58 + *(longlong *)(lVar15 + 8)) == 0x25) &&
       (*(float *)(param_1 + 0x280) * 0.5 <
        ABS(*(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5))) {
      if (0.0 <= *(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5) {
        FUN_140292c44(lVar13,0x20);
      }
      else {
        FUN_140292bec();
      }
      FUN_140292ab0(lVar13,0x2d0);
    }
    sVar6 = FUN_140292ca0(lVar13);
    if (((sVar6 == 0x1516) || (sVar6 = FUN_140292ca0(lVar13), sVar6 == 0x155e)) ||
       ((sVar6 = FUN_140292ca0(lVar13), sVar6 == 0x1560 ||
        (((sVar6 = FUN_140292ca0(lVar13), sVar6 == 0x1562 ||
          (sVar6 = FUN_140292ca0(lVar13), sVar6 == 0x1564)) ||
         (sVar6 = FUN_140292ca0(lVar13), sVar6 == 0x1566)))))) {
      uVar11 = FUN_1400a2050();
      uVar8 = FUN_1400077e8(uVar11);
      uVar9 = FUN_140008a88(uVar8);
      if (((*(uint *)(lVar13 + 0x3c) <= uVar9) && (*(char *)(param_1 + 0x1627) != '\0')) ||
         (*(char *)(param_1 + 0x184) != '\0')) {
        uVar11 = FUN_1400a20d8();
        lVar15 = FUN_140278860(uVar11,0x1516);
        if (lVar15 != 0) {
          FUN_140292ab0(lVar13,*(undefined4 *)(lVar15 + 0x10c));
        }
      }
    }
    if ((*(longlong *)(param_1 + 0x1c8) == 0) && (*(int *)(param_1 + 0x1e0) == 0)) {
      uVar7 = FUN_140292ca0(lVar13);
      uVar11 = FUN_1400a20d8();
      lVar13 = FUN_140278860(uVar11,uVar7);
      if (lVar13 != 0) {
        if ((((*(char *)(param_1 + 0x221) == '\0') && ((*(uint *)(param_1 + 0x230) >> 10 & 1) == 0))
            && (*(char *)(param_1 + 0x222) == '\0')) &&
           ((*(int *)(lVar13 + 4) == 6 && (*(char *)(param_1 + 0x184) != '\0')))) {
          DAT_14040b7b0 = DAT_14040b7b0 + 84408.5;
          local_68 = 0;
          local_80 = 0xf;
          local_88 = 0;
          local_98[0] = 0;
          local_78 = 0;
          uStack_70 = 0;
          FUN_140004d38(local_98,&DAT_1403fec10,0,0xffffffffffffffff);
          in_stack_ffffffffffffff18 = &local_78;
          FUN_140255e28(param_1,local_98,*(undefined4 *)(param_1 + 8),
                        *(float *)(param_1 + 0xc) + 1.0,in_stack_ffffffffffffff18,
                        *(undefined4 *)(param_1 + 0x1e4),1);
        }
        iVar10 = *(int *)(lVar13 + 4);
        if (((iVar10 - 6U < 2) || (iVar10 == 0x18)) ||
           ((iVar10 == 0x6c ||
            (((sVar6 = FUN_140292ca0(lVar12), sVar6 == 0xdaa &&
              ((*(byte *)(lVar12 + 8) >> 6 & 1) != 0)) || (*(int *)(lVar13 + 0x6c) == 0)))))) {
          DAT_14040b7ac = DAT_14040b7ac + 0x5a;
          iVar10 = FUN_14023cd50(*(undefined8 *)(param_1 + 0x1d0));
          if (2000 < iVar10) {
            DAT_14040b7ac = DAT_14040b7ac + 0x4a;
            FUN_14023cd7c(*(undefined8 *)(param_1 + 0x1d0));
          }
        }
      }
    }
  }
  if ((*(char *)(param_1 + 0x1627) != '\0') || (*(char *)(param_1 + 0x184) != '\0')) {
    *(undefined1 *)(param_1 + 0x162f) = 0;
  }
  uVar17 = (uint7)((ulonglong)in_stack_ffffffffffffff18 >> 8);
  if ((*(ushort *)(lVar12 + 8) >> 10 & 1) != 0) {
    DAT_14040b7b0 = DAT_14040b7b0 + 0.0;
    if (*(char *)(param_1 + 0x249) == '\0') {
      DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
      FUN_1400b7ca4(param_1 + 0x3c8,*(undefined1 *)(lVar12 + 10),*(undefined1 *)(lVar12 + 0xb),0,
                    (ulonglong)uVar17 << 8);
      uVar11 = FUN_1400a2050();
      uVar8 = FUN_1400077e8(uVar11);
      uVar8 = FUN_140008a88(uVar8);
      *(undefined4 *)(param_1 + 0x14c) = uVar8;
      cVar5 = FUN_14027c020(*(undefined2 *)(param_1 + 0x346));
      if (((cVar5 != '\0') ||
          (cVar5 = FUN_14027c020(*(undefined2 *)(param_1 + 0x342)), cVar5 != '\0')) ||
         ((*(short *)(param_1 + 0x342) == 0x1d5e || (*(short *)(param_1 + 0x342) == 0x1d6a)))) {
        DAT_14040b7ac = DAT_14040b7ac + 1;
        *(undefined1 *)(param_1 + 0x162f) = 1;
      }
    }
    uVar11 = FUN_1400a2050();
    uVar8 = FUN_1400077e8(uVar11);
    iVar10 = FUN_140008a88(uVar8);
    DAT_14040b7b0 = DAT_14040b7b0 + 3.0;
    if (DAT_14040b8d8 - DAT_14040b8e4 * 0.5 < (float)(uint)(iVar10 - *(int *)(param_1 + 0x14c))) {
      lVar12 = param_1 + 0x3c8;
      cVar5 = FUN_1400ace28(lVar12,0x1b54);
      if (((cVar5 == '\0') && (cVar5 = FUN_1400ace28(lVar12,0x1d5e), cVar5 == '\0')) &&
         (cVar5 = FUN_1400ace28(lVar12,0x1d6a), cVar5 == '\0')) {
        DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
        *(undefined1 *)(param_1 + 0x162f) = 0;
      }
    }
    *(undefined1 *)(param_1 + 0x249) = 1;
    return;
  }
  if (*(char *)(param_1 + 0x249) != '\0') {
    FUN_1400b7ca4(param_1 + 0x3c8,*(undefined1 *)(lVar12 + 10),*(undefined1 *)(lVar12 + 0xb),1,
                  (ulonglong)uVar17 << 8);
  }
  *(undefined1 *)(param_1 + 0x249) = 0;
  return;
}


