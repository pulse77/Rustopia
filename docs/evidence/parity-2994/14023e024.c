
void FUN_14023e024(longlong param_1)

{
  byte bVar1;
  byte bVar2;
  ushort uVar3;
  bool bVar4;
  bool bVar5;
  char cVar6;
  int iVar7;
  int iVar8;
  longlong lVar9;
  undefined8 uVar10;
  float *pfVar11;
  float *pfVar12;
  undefined8 uVar13;
  float fVar14;
  float fVar15;
  float fVar16;
  float fVar17;
  char local_res8 [8];
  char local_res10 [8];
  undefined1 local_res18 [8];
  float local_res20;
  float local_res24;
  float *in_stack_fffffffffffffec8;
  float local_128;
  float local_124;
  undefined4 local_118 [2];
  undefined8 local_110;
  float local_108;
  float local_104;
  float local_f8;
  float local_f4;
  float local_f0;
  float local_ec;
  undefined8 *local_e8 [23];
  
  local_110 = 0xfffffffffffffffe;
  bVar4 = false;
  if (*(char *)(param_1 + 0x4c) != '\0') {
    return;
  }
  if (*(longlong *)(param_1 + 0x1c8) != 0) {
    FUN_14023c1b0();
  }
  if (*(int *)(param_1 + 0x1b4) != 0) {
    if (DAT_14040b7b0 < 179.558) {
      DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
    }
    lVar9 = FUN_1400a2050();
    fVar15 = *(float *)(param_1 + 0x1b8) - (float)*(int *)(lVar9 + 0x308) / 1000.0;
    *(float *)(param_1 + 0x1b8) = fVar15;
    if (fVar15 <= 0.0) {
      *(undefined8 *)(param_1 + 0x1b4) = 0;
      iVar7 = FUN_1402d3d58();
      if (iVar7 % 100 == 3) {
        DAT_14040b7b0 = DAT_14040b7b0 + (float)(int)DAT_14040b7a8;
      }
    }
  }
  fVar15 = DAT_14040b8b8 - DAT_14040b8c4 * 0.5;
  uVar10 = FUN_1400a2050();
  iVar7 = FUN_140007814(uVar10);
  fVar15 = (float)iVar7 / fVar15;
  DAT_14040b7b0 = DAT_14040b7b0 + 203154.0;
  FUN_14008e514(param_1 + 0x2fc);
  if (0.0 < *(float *)(param_1 + 0x148)) {
    DAT_14040b7ac = DAT_14040b7ac + 5;
    *(float *)(param_1 + 0x148) = *(float *)(param_1 + 0x148) - fVar15;
    DAT_14040b7ac = DAT_14040b7ac + 1;
    if (*(float *)(param_1 + 0x148) <= 0.0 && *(float *)(param_1 + 0x148) != 0.0) {
      *(undefined4 *)(param_1 + 0x148) = 0;
    }
  }
  FUN_14024b4bc(param_1);
  if (*(float *)(param_1 + 0x1c18) - *(float *)(param_1 + 0x1c24) * 0.5 == 0.0) {
LAB_14023e493:
    if (*(longlong *)(param_1 + 0x1c8) == 0) {
      lVar9 = *(longlong *)(param_1 + 0x1bc8);
      if ((lVar9 != 0) &&
         (*(byte *)(param_1 + 0x249) != ((byte)((ushort)*(undefined2 *)(lVar9 + 8) >> 10) & 1))) {
        *(undefined4 *)(param_1 + 0x308) = 0xe;
        bVar1 = *(byte *)(lVar9 + 0xb);
        bVar2 = *(byte *)(lVar9 + 10);
        DAT_14040b7ac = DAT_14040b7ac + 1;
        cVar6 = FUN_1402470e0(param_1);
        if (cVar6 != '\0') {
          local_108 = *(float *)(param_1 + 8);
          local_104 = *(float *)(param_1 + 0xc);
          local_128 = (float)bVar2;
          local_124 = (float)bVar1;
          uVar10 = FUN_1400a6e70();
          in_stack_fffffffffffffec8 =
               (float *)((ulonglong)in_stack_fffffffffffffec8 & 0xffffffff00000000);
          FUN_1401aa9f8(uVar10,&local_108,&local_128,0xe,in_stack_fffffffffffffec8);
        }
      }
      if ((0.0 < *(float *)(param_1 + 0x150) - *(float *)(param_1 + 0x15c) * 0.5) &&
         (*(float *)(param_1 + 0x1c18) - *(float *)(param_1 + 0x1c24) * 0.5 == 0.0)) {
        fVar17 = *(float *)(param_1 + 0x15c);
        fVar14 = *(float *)(param_1 + 0x150);
        fVar16 = DAT_14040b8b8 - DAT_14040b8c4 * 0.5;
        uVar10 = FUN_1400a2050();
        iVar7 = FUN_140007814(uVar10);
        fVar17 = (fVar14 - fVar17 * 0.5) - (float)iVar7 / fVar16;
        *(float *)(param_1 + 0x150) = *(float *)(param_1 + 0x15c) * 0.5 + fVar17;
        *(float *)(param_1 + 0x158) = fVar17 + *(float *)(param_1 + 0x15c);
      }
      lVar9 = FUN_1400a2050();
      iVar7 = FUN_140062ed8(lVar9 + 0x2e0);
      if (7 < iVar7) {
        lVar9 = FUN_1400a2050();
        fVar17 = (float)FUN_140062ee4(lVar9 + 0x2e0);
        lVar9 = FUN_1400a6e18();
        fVar14 = (float)FUN_14015f0a8(lVar9 + 0xfb8);
        fVar17 = ABS(fVar17 / fVar14 - 1.0);
        if (0.2 < fVar17) {
          *(undefined4 *)(param_1 + 0x308) = 0xf;
          DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
          cVar6 = FUN_1402470e0(param_1);
          if (cVar6 != '\0') {
            local_104 = 0.0;
            local_128 = *(float *)(param_1 + 8);
            local_124 = *(float *)(param_1 + 0xc);
            local_108 = fVar17;
            uVar10 = FUN_1400a6e70();
            in_stack_fffffffffffffec8 =
                 (float *)((ulonglong)in_stack_fffffffffffffec8 & 0xffffffff00000000);
            FUN_1401aa9f8(uVar10,&local_128,&local_108,0xf,in_stack_fffffffffffffec8);
          }
        }
      }
      lVar9 = FUN_1400a2050();
      if (*(char *)(lVar9 + 0x304) == '\0') {
        fVar17 = *(float *)(lVar9 + 0x30c);
      }
      else {
        fVar17 = 0.0;
      }
      lVar9 = FUN_1400a6e18();
      if (*(char *)(lVar9 + 0xfd8) == '\0') {
        fVar14 = *(float *)(lVar9 + 0xfe0);
      }
      else {
        fVar14 = 0.0;
      }
      if (fVar17 != fVar14) {
        lVar9 = FUN_1400a2050();
        fVar17 = (float)FUN_140062ee4(lVar9 + 0x2e0);
        lVar9 = FUN_1400a6e18();
        fVar14 = (float)FUN_14015f0a8(lVar9 + 0xfb8);
        DAT_14040b7b0 = DAT_14040b7b0 + 192344.0;
        fVar17 = ABS(fVar17 / fVar14 - 1.0);
        DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
        if (0.01 < fVar17) {
          *(undefined4 *)(param_1 + 0x308) = 0x10;
          cVar6 = FUN_1402470e0(param_1);
          if (cVar6 != '\0') {
            local_104 = 0.0;
            local_128 = *(float *)(param_1 + 8);
            local_124 = *(float *)(param_1 + 0xc);
            local_108 = fVar17;
            uVar10 = FUN_1400a6e70();
            in_stack_fffffffffffffec8 =
                 (float *)((ulonglong)in_stack_fffffffffffffec8 & 0xffffffff00000000);
            FUN_1401aa9f8(uVar10,&local_128,&local_108,0x10,in_stack_fffffffffffffec8);
          }
        }
      }
      lVar9 = FUN_1400a6e18();
      *(int *)(lVar9 + 0xfdc) = *(int *)(lVar9 + 0xfdc) + -0x125;
      iVar7 = *(int *)(lVar9 + 0xfdc);
      uVar10 = FUN_1400a2050();
      iVar8 = FUN_140007814(uVar10);
      if (iVar8 != iVar7) {
        *(undefined4 *)(param_1 + 0x308) = 0x10;
        cVar6 = FUN_1402470e0(param_1);
        if (cVar6 != '\0') {
          local_108 = 0.0;
          local_104 = 0.0;
          local_128 = *(float *)(param_1 + 8);
          local_124 = *(float *)(param_1 + 0xc);
          uVar10 = FUN_1400a6e70();
          in_stack_fffffffffffffec8 =
               (float *)((ulonglong)in_stack_fffffffffffffec8 & 0xffffffff00000000);
          FUN_1401aa9f8(uVar10,&local_128,&local_108,0x10,in_stack_fffffffffffffec8);
        }
      }
      lVar9 = FUN_1400a2050();
      cVar6 = FUN_1400630c0(lVar9 + 0x2e0);
      if (cVar6 == '\0') {
        *(undefined4 *)(param_1 + 0x308) = 0x11;
        cVar6 = FUN_1402470e0(param_1);
        if (cVar6 != '\0') {
          local_108 = 0.0;
          local_104 = 0.0;
          local_128 = *(float *)(param_1 + 8);
          local_124 = *(float *)(param_1 + 0xc);
          uVar10 = FUN_1400a6e70();
          in_stack_fffffffffffffec8 =
               (float *)((ulonglong)in_stack_fffffffffffffec8 & 0xffffffff00000000);
          FUN_1401aa9f8(uVar10,&local_128,&local_108,0x11,in_stack_fffffffffffffec8);
        }
      }
      if (0.2 < ABS(*(float *)(param_1 + 0x278) -
                    ((*(float *)(param_1 + 0x270) - *(float *)(param_1 + 0x27c) * 0.5) +
                    *(float *)(param_1 + 0x27c)))) {
        *(undefined4 *)(param_1 + 0x308) = 0x14;
        cVar6 = FUN_1402470e0(param_1);
        if (cVar6 != '\0') {
          local_108 = 0.0;
          local_104 = 0.0;
          local_128 = *(float *)(param_1 + 8);
          local_124 = *(float *)(param_1 + 0xc);
          uVar10 = FUN_1400a6e70();
          in_stack_fffffffffffffec8 =
               (float *)((ulonglong)in_stack_fffffffffffffec8 & 0xffffffff00000000);
          FUN_1401aa9f8(uVar10,&local_128,&local_108,0x14,in_stack_fffffffffffffec8);
        }
      }
      if (0.2 < ABS(*(float *)(param_1 + 0x268) -
                    ((*(float *)(param_1 + 0x260) - *(float *)(param_1 + 0x26c) * 0.5) +
                    *(float *)(param_1 + 0x26c)))) {
        if (DAT_14040b7b0 < 176.782) {
          DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
        }
        *(undefined4 *)(param_1 + 0x308) = 0x15;
        cVar6 = FUN_1402470e0(param_1);
        if (cVar6 != '\0') {
          local_108 = 0.0;
          local_104 = 0.0;
          local_128 = *(float *)(param_1 + 8);
          local_124 = *(float *)(param_1 + 0xc);
          uVar10 = FUN_1400a6e70();
          in_stack_fffffffffffffec8 =
               (float *)((ulonglong)in_stack_fffffffffffffec8 & 0xffffffff00000000);
          FUN_1401aa9f8(uVar10,&local_128,&local_108,0x15,in_stack_fffffffffffffec8);
        }
      }
      uVar10 = FUN_1400a2050();
      iVar7 = FUN_140007814(uVar10);
      lVar9 = FUN_1400a6e18();
      if (*(int *)(lVar9 + 0xf60) != iVar7) {
        DAT_14040b7b0 = DAT_14040b7b0 + 8.0;
        *(undefined4 *)(param_1 + 0x308) = 0x12;
        DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
        cVar6 = FUN_1402470e0(param_1);
        if (cVar6 != '\0') {
          local_108 = 0.0;
          local_104 = 0.0;
          local_128 = *(float *)(param_1 + 8);
          local_124 = *(float *)(param_1 + 0xc);
          uVar10 = FUN_1400a6e70();
          in_stack_fffffffffffffec8 =
               (float *)((ulonglong)in_stack_fffffffffffffec8 & 0xffffffff00000000);
          FUN_1401aa9f8(uVar10,&local_128,&local_108,0x12,in_stack_fffffffffffffec8);
        }
      }
      if ((0.2 < ABS(*(float *)(param_1 + 600) -
                     ((*(float *)(param_1 + 0x250) - *(float *)(param_1 + 0x25c) * 0.5) +
                     *(float *)(param_1 + 0x25c)))) && (*(int *)(param_1 + 0x308) == 0)) {
        *(undefined4 *)(param_1 + 0x308) = 7;
        DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
        fVar17 = *(float *)(param_1 + 0x25c);
        fVar14 = *(float *)(param_1 + 0x250);
        cVar6 = FUN_1402470e0(param_1);
        if (cVar6 != '\0') {
          local_104 = 0.0;
          local_128 = *(float *)(param_1 + 8);
          local_124 = *(float *)(param_1 + 0xc);
          local_108 = fVar14 - fVar17 * 0.5;
          uVar10 = FUN_1400a6e70();
          in_stack_fffffffffffffec8 =
               (float *)((ulonglong)in_stack_fffffffffffffec8 & 0xffffffff00000000);
          FUN_1401aa9f8(uVar10,&local_128,&local_108,7,in_stack_fffffffffffffec8);
        }
      }
      cVar6 = FUN_1402548b4(param_1);
      if ((cVar6 == '\0') && (*(int *)(param_1 + 0x308) == 0)) {
        *(undefined4 *)(param_1 + 0x308) = 0x1b;
        DAT_14040b7ac = DAT_14040b7ac + 0x37;
        cVar6 = FUN_1402470e0(param_1);
        if (cVar6 != '\0') {
          local_108 = *(float *)(param_1 + 0x20);
          local_104 = *(float *)(param_1 + 0x24);
          local_128 = *(float *)(param_1 + 0x10);
          local_124 = *(float *)(param_1 + 0x14);
          uVar10 = FUN_1400a6e70();
          in_stack_fffffffffffffec8 =
               (float *)((ulonglong)in_stack_fffffffffffffec8 & 0xffffffff00000000);
          FUN_1401aa9f8(uVar10,&local_128,&local_108,0x1b,in_stack_fffffffffffffec8);
        }
      }
      cVar6 = FUN_14025491c(param_1);
      if (cVar6 == '\0') {
        if (*(int *)(param_1 + 0x308) == 0) {
          *(undefined4 *)(param_1 + 0x308) = 1;
          cVar6 = FUN_1402470e0(param_1);
          if (cVar6 != '\0') {
            local_108 = *(float *)(param_1 + 0x18);
            local_104 = *(float *)(param_1 + 0x1c);
            local_128 = *(float *)(param_1 + 8);
            local_124 = *(float *)(param_1 + 0xc);
            uVar10 = FUN_1400a6e70();
            uVar13 = 1;
LAB_14023ecff:
            in_stack_fffffffffffffec8 =
                 (float *)((ulonglong)in_stack_fffffffffffffec8 & 0xffffffff00000000);
            FUN_1401aa9f8(uVar10,&local_128,&local_108,uVar13,in_stack_fffffffffffffec8);
          }
        }
      }
      else if ((*(char *)(param_1 + 0x221) == '\0') && (*(char *)(param_1 + 0x222) == '\0')) {
        uVar10 = FUN_1400a6e70();
        lVar9 = FUN_1401a9628(uVar10);
        fVar17 = *(float *)(lVar9 + 0x20);
        uVar10 = FUN_1400a6e70();
        fVar14 = (float)FUN_1401ab3d8(uVar10);
        if (fVar17 < fVar14) {
          uVar10 = FUN_1400a6e70();
          lVar9 = FUN_1401a9628(uVar10);
          if ((*(float *)(lVar9 + 0x20) != 1.0) && (cVar6 = FUN_1402470e0(param_1), cVar6 != '\0'))
          {
            uVar10 = FUN_1400a6e70();
            lVar9 = FUN_1401a9628(uVar10);
            local_108 = *(float *)(lVar9 + 0x20) * 2.0;
            local_104 = 0.0;
            local_128 = *(float *)(param_1 + 8);
            local_124 = *(float *)(param_1 + 0xc);
            uVar10 = FUN_1400a6e70();
            uVar13 = 2;
            goto LAB_14023ecff;
          }
        }
      }
      if (*(int *)(param_1 + 0x1e0) != 1) {
        FUN_140242268(param_1);
      }
      if ((((*(char *)(param_1 + 0x220) != '\0') && (*(char *)(param_1 + 0x221) == '\0')) &&
          (*(char *)(param_1 + 0x222) == '\0')) &&
         (DAT_14040b7ac = DAT_14040b7ac + 1, *(int *)(param_1 + 0x308) == 0)) {
        *(undefined4 *)(param_1 + 0x308) = 0x13;
        DAT_14040b7b0 = DAT_14040b7b0 + 274633.0;
        cVar6 = FUN_1402470e0(param_1);
        if (cVar6 != '\0') {
          local_108 = 0.0;
          local_104 = 0.0;
          local_128 = *(float *)(param_1 + 8);
          local_124 = *(float *)(param_1 + 0xc);
          uVar10 = FUN_1400a6e70();
          in_stack_fffffffffffffec8 =
               (float *)((ulonglong)in_stack_fffffffffffffec8 & 0xffffffff00000000);
          FUN_1401aa9f8(uVar10,&local_128,&local_108,0x13,in_stack_fffffffffffffec8);
        }
      }
      FUN_140251994(param_1);
      if (*(longlong **)(param_1 + 0x1c0) != (longlong *)0x0) {
        (**(code **)(**(longlong **)(param_1 + 0x1c0) + 8))();
      }
      FUN_140255c84(param_1,&local_f8);
      local_104 = (local_ec - local_f4) * 0.5 + local_f4;
      local_108 = (local_f0 - local_f8) * 0.5 + local_f8;
      uVar10 = FUN_1401b4bb8();
      lVar9 = FUN_14029f384(uVar10,&local_108);
      DAT_14040b7b0 = DAT_14040b7b0 + 2.0;
      if (lVar9 != 0) {
        uVar3 = *(ushort *)(lVar9 + 4);
        lVar9 = FUN_1400a20d8();
        lVar9 = (ulonglong)uVar3 * 0x378 + *(longlong *)(lVar9 + 8);
        if ((lVar9 != 0) &&
           ((cVar6 = FUN_14027def4(lVar9), cVar6 != '\0' || (*(int *)(lVar9 + 4) == 0x1b)))) {
          bVar4 = true;
        }
      }
      lVar9 = FUN_1401b4b9c();
      FUN_1402538c0(local_e8,lVar9 + 0x24c8,&local_res20);
      local_118[0] = 0xffffffff;
      bVar5 = false;
      local_res8[0] = '\0';
      fVar17 = 0.0;
      fVar14 = 0.0;
      if ((!bVar4) && (*(char *)(param_1 + 0x165c) != '\x06')) {
        DAT_14040b7ac = DAT_14040b7ac + 1;
        local_res24 = *(float *)(param_1 + 0x14) * 0.5 + *(float *)(param_1 + 0xc);
        local_res20 = *(float *)(param_1 + 0x10) * 0.5 + *(float *)(param_1 + 8);
        in_stack_fffffffffffffec8 = (float *)local_res8;
        pfVar11 = (float *)FUN_1402543e0(&local_128,local_e8,&local_res20,
                                         *(float *)(param_1 + 0x19c) -
                                         *(float *)(param_1 + 0x1a8) * 0.5,in_stack_fffffffffffffec8
                                         ,local_118);
        fVar17 = *pfVar11;
        fVar14 = pfVar11[1];
        DAT_14040b7ac = DAT_14040b7ac + 1;
        if ((fVar17 != 0.0) || (bVar5 = false, fVar14 != 0.0)) {
          bVar5 = true;
        }
        if (local_res8[0] != '\0') {
          DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
          if ((0.0 < *(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5) &&
             (fVar14 < 0.0)) {
            DAT_14040b7b0 = DAT_14040b7b0 + 5.0;
            fVar14 = (*(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5) * -1.0;
          }
          fVar17 = 0.0;
        }
      }
      local_res18[0] = 0;
      DAT_14040b7b0 = DAT_14040b7b0 + 151270.0;
      local_res10[0] = '\0';
      if (DAT_14040b7b0 < 74.0725) {
        DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
      }
      if ((*(int *)(param_1 + 0x1e0) == 0) && ((*(uint *)(param_1 + 0x230) >> 0xb & 1) == 0)) {
        local_res20 = *(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5;
        local_128 = *(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5;
        in_stack_fffffffffffffec8 = &local_128;
        FUN_140255f80(param_1);
        DAT_14040b7ac = DAT_14040b7ac + 1;
        if (*(char *)(param_1 + 0x1be0) != '\0') {
          *(undefined1 *)(param_1 + 0x1be0) = 0;
        }
        *(float *)(param_1 + 0x18c) = *(float *)(param_1 + 0x198) * 0.5 + local_res20;
        *(float *)(param_1 + 0x194) = *(float *)(param_1 + 0x198) + local_res20;
        *(float *)(param_1 + 0x19c) = *(float *)(param_1 + 0x1a8) * 0.5 + local_128;
        *(float *)(param_1 + 0x1a4) = *(float *)(param_1 + 0x1a8) + local_128;
        FUN_140248b8c(param_1);
        FUN_14024bcd8(param_1);
        if ((((0.2 < ABS(DAT_14040b7c0 - ((DAT_14040b7b8 - DAT_14040b7c4 * 0.5) + DAT_14040b7c4)))
             || (0.2 < ABS(DAT_14040b7d0 - ((DAT_14040b7c8 - DAT_14040b7d4 * 0.5) + DAT_14040b7d4)))
             ) || (0.2 < ABS(DAT_14040b7e0 - ((DAT_14040b7d8 - DAT_14040b7e4 * 0.5) + DAT_14040b7e4)
                            ))) ||
           (((((0.2 < ABS(DAT_14040b7f0 - ((DAT_14040b7e8 - DAT_14040b7f4 * 0.5) + DAT_14040b7f4))
               || (0.2 < ABS(DAT_14040b800 - ((DAT_14040b7f8 - DAT_14040b804 * 0.5) + DAT_14040b804)
                            ))) ||
              ((0.2 < ABS(DAT_14040b810 - ((DAT_14040b808 - DAT_14040b814 * 0.5) + DAT_14040b814))
               || ((0.2 < ABS(DAT_14040b820 -
                              ((DAT_14040b818 - DAT_14040b824 * 0.5) + DAT_14040b824)) ||
                   (0.2 < ABS(DAT_14040b830 -
                              ((DAT_14040b828 - DAT_14040b834 * 0.5) + DAT_14040b834)))))))) ||
             (0.2 < ABS(DAT_14040b840 - ((DAT_14040b838 - DAT_14040b844 * 0.5) + DAT_14040b844))))
            || ((((0.2 < ABS(DAT_14040b850 - ((DAT_14040b848 - DAT_14040b854 * 0.5) + DAT_14040b854)
                            ) ||
                  (0.2 < ABS(DAT_14040b860 - ((DAT_14040b858 - DAT_14040b864 * 0.5) + DAT_14040b864)
                            ))) ||
                 (0.2 < ABS(DAT_14040b870 - ((DAT_14040b868 - DAT_14040b874 * 0.5) + DAT_14040b874))
                 )) || ((0.2 < ABS(DAT_14040b880 -
                                   ((DAT_14040b878 - DAT_14040b884 * 0.5) + DAT_14040b884)) ||
                        (0.2 < ABS(DAT_14040b8f0 -
                                   ((DAT_14040b8e8 - DAT_14040b8f4 * 0.5) + DAT_14040b8f4))))))))))
        {
          *(undefined4 *)(param_1 + 0x308) = 0x19;
          if (DAT_14040b7b0 < 107.262) {
            DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
          }
          cVar6 = FUN_1402470e0(param_1);
          if (cVar6 != '\0') {
            local_108 = 0.0;
            local_104 = 0.0;
            local_f8 = *(float *)(param_1 + 8);
            local_f4 = *(float *)(param_1 + 0xc);
            uVar10 = FUN_1400a6e70();
            in_stack_fffffffffffffec8 =
                 (float *)((ulonglong)in_stack_fffffffffffffec8 & 0xffffffff00000000);
            FUN_1401aa9f8(uVar10,&local_f8,&local_108,0x19,in_stack_fffffffffffffec8);
          }
        }
        else {
          DAT_14040b7ac = DAT_14040b7ac + 1;
        }
        FUN_14024f6d0(param_1);
        if ((0.2 < ABS(*(float *)(param_1 + 0x194) -
                       ((*(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5) +
                       *(float *)(param_1 + 0x198)))) ||
           (0.2 < ABS(*(float *)(param_1 + 0x1a4) -
                      ((*(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5) +
                      *(float *)(param_1 + 0x1a8))))) {
          *(undefined4 *)(param_1 + 0x308) = 0xb;
          DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
          cVar6 = FUN_1402470e0(param_1);
          if (cVar6 != '\0') {
            local_104 = *(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5;
            local_108 = *(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5;
            local_f8 = *(float *)(param_1 + 8);
            local_f4 = *(float *)(param_1 + 0xc);
            uVar10 = FUN_1400a6e70();
            in_stack_fffffffffffffec8 =
                 (float *)((ulonglong)in_stack_fffffffffffffec8 & 0xffffffff00000000);
            FUN_1401aa9f8(uVar10,&local_108,&local_f8,0xb,in_stack_fffffffffffffec8);
          }
        }
      }
      if (*(int *)(param_1 + 0x1e0) != 1) {
        if ((*(byte *)(param_1 + 0x230) & 1) == 0) {
          in_stack_fffffffffffffec8 = (float *)local_res18;
          FUN_14025572c(param_1,((*(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5) +
                                fVar17) * fVar15,
                        ((*(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5) + fVar14)
                        * fVar15,*(undefined4 *)(param_1 + 0x1e4),in_stack_fffffffffffffec8,
                        local_res10);
          DAT_14040b7b0 = DAT_14040b7b0 + 165620.0;
          DAT_14040b7ac = DAT_14040b7ac + 0x87;
          if ((((bVar5) && (local_res10[0] != '\0')) &&
              (0.0 < *(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5)) &&
             (fVar14 < 0.0)) {
            *(float *)(param_1 + 0x19c) = *(float *)(param_1 + 0x1a8) * 0.5 + 0.0;
            *(float *)(param_1 + 0x1a4) = *(float *)(param_1 + 0x1a8) + 0.0;
          }
        }
        else {
          if (*(char *)(param_1 + 0x1d8) == '\0') {
            if (*(char *)(param_1 + 0x248) != '\0') {
LAB_14023f805:
              *(undefined1 *)(param_1 + 0x184) = 0;
              goto LAB_14023f80c;
            }
            FUN_140255704(param_1);
          }
          else {
            if (*(char *)(param_1 + 0x248) != '\0') goto LAB_14023f805;
LAB_14023f80c:
            *(float *)(param_1 + 0xc) =
                 (*(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5) * fVar15 +
                 *(float *)(param_1 + 0xc);
            DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
          }
          *(float *)(param_1 + 8) =
               (*(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5) * fVar15 +
               *(float *)(param_1 + 8);
          lVar9 = FUN_1401b4bb8();
          if ((float)*(int *)(lVar9 + 8) * 32.0 < *(float *)(param_1 + 8)) {
            lVar9 = FUN_1401b4bb8();
            *(float *)(param_1 + 8) = (float)*(int *)(lVar9 + 8) * 32.0;
          }
          if (*(float *)(param_1 + 8) <= -32.0 && *(float *)(param_1 + 8) != -32.0) {
            *(undefined4 *)(param_1 + 8) = 0xc2000000;
          }
        }
      }
      FUN_1402508f8(param_1);
      if (((0.2 < ABS(*(float *)(param_1 + 0x194) -
                      ((*(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5) +
                      *(float *)(param_1 + 0x198)))) ||
          (0.2 < ABS(*(float *)(param_1 + 0x1a4) -
                     ((*(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5) +
                     *(float *)(param_1 + 0x1a8))))) &&
         (cVar6 = FUN_1402470e0(param_1), cVar6 != '\0')) {
        local_104 = *(float *)(param_1 + 0x19c) - *(float *)(param_1 + 0x1a8) * 0.5;
        local_108 = *(float *)(param_1 + 0x18c) - *(float *)(param_1 + 0x198) * 0.5;
        local_f8 = *(float *)(param_1 + 8);
        local_f4 = *(float *)(param_1 + 0xc);
        uVar10 = FUN_1400a6e70();
        FUN_1401aa9f8(uVar10,&local_108,&local_f8,0xb,
                      (ulonglong)in_stack_fffffffffffffec8 & 0xffffffff00000000);
      }
      FUN_140253e00(local_e8,&local_res20,*local_e8[0],local_e8[0]);
      FUN_140004184(local_e8[0],1,0x20);
      goto LAB_14023fbef;
    }
  }
  else {
    if ((*(byte *)(param_1 + 0x232) & 1) != 0) {
      DAT_14040b7b0 = DAT_14040b7b0 + 0.0;
      FUN_140247794(param_1);
      goto LAB_14023e493;
    }
    fVar17 = *(float *)(param_1 + 0x1c14);
    fVar14 = *(float *)(param_1 + 0x1c08);
    uVar10 = FUN_1400a2050();
    iVar7 = FUN_140007814(uVar10);
    fVar16 = (float)(iVar7 + (int)(fVar14 - fVar17 * 0.5));
    fVar17 = *(float *)(param_1 + 0x1c14);
    fVar14 = fVar17 * 0.5 + fVar16;
    *(float *)(param_1 + 0x1c08) = fVar14;
    *(float *)(param_1 + 0x1c10) = fVar16 + fVar17;
    if ((int)(fVar14 - fVar17 * 0.5) < 0x5dd) {
      if ((int)(*(float *)(param_1 + 0x1c08) - *(float *)(param_1 + 0x1c14) * 0.5) < 0x3e9) {
        if ((500 < (int)(*(float *)(param_1 + 0x1c08) - *(float *)(param_1 + 0x1c14) * 0.5)) &&
           ((int)(*(float *)(param_1 + 0x1c38) - *(float *)(param_1 + 0x1c44) * 0.5) == 0)) {
          fVar17 = *(float *)(param_1 + 0x1c44) * 0.5 + 1.0;
          fVar14 = *(float *)(param_1 + 0x1c44) + 1.0;
          goto LAB_14023e46c;
        }
      }
      else {
        iVar7 = FUN_1402d3d58();
        if (iVar7 % 100 == 0x28) {
          DAT_14040b7b0 = DAT_14040b7b0 + (float)(int)DAT_14040b7a8;
        }
        if ((int)(*(float *)(param_1 + 0x1c38) - *(float *)(param_1 + 0x1c44) * 0.5) == 1) {
          fVar17 = *(float *)(param_1 + 0x1c44) * 0.5 + 2.0;
          fVar14 = *(float *)(param_1 + 0x1c44) + 2.0;
LAB_14023e46c:
          *(float *)(param_1 + 0x1c40) = fVar14;
          *(float *)(param_1 + 0x1c38) = fVar17;
          goto LAB_14023e47c;
        }
      }
      goto LAB_14023e493;
    }
    DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
    if ((int)(*(float *)(param_1 + 0x1c38) - *(float *)(param_1 + 0x1c44) * 0.5) != 2)
    goto LAB_14023e493;
    *(float *)(param_1 + 0x1c38) = *(float *)(param_1 + 0x1c44) * 0.5 + 3.0;
    *(float *)(param_1 + 0x1c40) = *(float *)(param_1 + 0x1c44) + 3.0;
LAB_14023e47c:
    if (*(longlong *)(param_1 + 0x1c8) == 0) {
      *(uint *)(param_1 + 0x1dc) = *(uint *)(param_1 + 0x1dc) | 0x1000800;
      goto LAB_14023e493;
    }
  }
  pfVar11 = (float *)FUN_140255c84(param_1,local_e8);
  uVar10 = FUN_1401b4b80();
  pfVar12 = (float *)FUN_1402a6fe0(uVar10,&local_f8);
  if ((((pfVar12[2] < *pfVar11 || pfVar12[2] == *pfVar11) ||
       (pfVar11[2] < *pfVar12 || pfVar11[2] == *pfVar12)) ||
      (pfVar12[3] < pfVar11[1] || pfVar12[3] == pfVar11[1])) ||
     ((pfVar11[3] < pfVar12[1] || pfVar11[3] == pfVar12[1] ||
      (lVar9 = FUN_1400a6e18(), *(float *)(lVar9 + 0x1320) < 0.1)))) {
    DAT_14040b7b0 = DAT_14040b7b0 + 4.0;
    *(float *)(param_1 + 8) = *(float *)(param_1 + 8) + *(float *)(param_1 + 0x1ec);
    *(float *)(param_1 + 0xc) = *(float *)(param_1 + 0x1f0) + *(float *)(param_1 + 0xc);
  }
  else {
    FUN_140255d5c(param_1);
    if ((*(byte *)(param_1 + 0x230) & 1) == 0) {
      FUN_140255704(param_1);
    }
    else {
      *(float *)(param_1 + 8) = *(float *)(param_1 + 0x1ec) + *(float *)(param_1 + 8);
      *(float *)(param_1 + 0xc) = *(float *)(param_1 + 0x1f0) + *(float *)(param_1 + 0xc);
    }
    FUN_1402508f8(param_1);
  }
LAB_14023fbef:
  FUN_14024f870(param_1);
  DAT_14040b7ac = DAT_14040b7ac + 0x22;
  FUN_1400a9a98(param_1 + 0x3c8,param_1);
  FUN_1400aada0(param_1 + 0x3c8);
  if (*(longlong *)(param_1 + 0x1d0) != 0) {
    FUN_14023cab0();
  }
  FUN_140254868(param_1);
  if (*(longlong *)(param_1 + 0x1c8) == 0) {
    DAT_14040b7b0 = DAT_14040b7b0 + 7.0;
    FUN_140254880(param_1);
  }
  return;
}

