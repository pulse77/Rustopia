
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

ulonglong FUN_1400e28a4(undefined1 *param_1,float param_2,float param_3,int param_4,uint param_5,
                       char param_6)

{
  undefined1 uVar1;
  longlong *plVar2;
  bool bVar3;
  char cVar4;
  int iVar5;
  undefined4 uVar6;
  int iVar7;
  uint uVar8;
  ulonglong uVar9;
  undefined8 uVar10;
  ulonglong uVar11;
  longlong lVar12;
  undefined8 uVar13;
  ulonglong uVar14;
  longlong *plVar15;
  uint uVar16;
  byte bVar17;
  longlong lVar18;
  uint uVar19;
  float fVar20;
  float fVar21;
  undefined1 auStack_1a8 [32];
  float *local_188;
  float *local_180;
  undefined8 *local_178;
  uint local_170;
  float local_168;
  float *local_160;
  char local_158;
  undefined1 local_150;
  float local_148;
  float local_144;
  undefined8 local_138;
  undefined8 local_128;
  uint local_118;
  float local_110;
  float local_10c;
  float local_100 [2];
  float local_f8 [2];
  undefined8 local_f0;
  undefined1 local_e8;
  undefined7 uStack_e7;
  undefined8 local_d8;
  ulonglong local_d0;
  undefined1 local_c8;
  undefined7 uStack_c7;
  undefined8 local_b8;
  ulonglong local_b0;
  ulonglong local_a8;
  
  local_f0 = 0xfffffffffffffffe;
  local_a8 = DAT_1403fff60 ^ (ulonglong)auStack_1a8;
  uVar11 = 0;
  local_118 = 0;
  uVar9 = *(ulonglong *)(param_1 + 8);
  if (*(char *)(uVar9 + 0x125e) != '\0') {
    return uVar9;
  }
  if (param_4 == 0) {
    return uVar9;
  }
  local_138 = param_1;
  local_100[0] = param_3;
  local_f8[0] = param_2;
  uVar9 = FUN_14027c810(param_4);
  if ((char)uVar9 != '\0') {
    return uVar9;
  }
  if (param_4 == 0xc3e) {
    return uVar9;
  }
  if (param_4 == 0x1774) {
    return uVar9;
  }
  if (param_4 == 0x1c88) {
    return uVar9;
  }
  if (param_4 == 0x1ee6) {
    return uVar9;
  }
  uVar9 = *(ulonglong *)(param_1 + 8);
  if (((*(byte *)(uVar9 + 0x1226) & 1) != 0) && (param_4 == 0x218a)) {
    return uVar9;
  }
  bVar3 = false;
  plVar15 = *(longlong **)(uVar9 + 0x1600);
  local_128 = 0;
  uVar14 = (ulonglong)((longlong)*(longlong **)(uVar9 + 0x1608) + (7 - (longlong)plVar15)) >> 3;
  if (*(longlong **)(uVar9 + 0x1608) < plVar15) {
    uVar14 = uVar11;
  }
  if (uVar14 != 0) {
    do {
      plVar2 = (longlong *)*plVar15;
      if (*(int *)((longlong)plVar2 + 0x1c) == param_4) {
        local_180 = (float *)CONCAT71(local_180._1_7_,param_6);
        local_188 = (float *)CONCAT44(local_188._4_4_,param_5);
        (**(code **)(*plVar2 + 0x60))(plVar2,param_2,param_3,param_4);
        iVar5 = FUN_1402d3d58();
        if (iVar5 % 100 == 10) {
          DAT_14040a8b0 = DAT_14040a8b0 + (float)(int)DAT_14040a8a8;
        }
        cVar4 = (**(code **)(*plVar2 + 0x138))(plVar2,6);
        if (cVar4 != '\0') {
          bVar3 = true;
        }
      }
      plVar15 = plVar15 + 1;
      local_128 = local_128 + 1;
    } while (local_128 != uVar14);
    if (bVar3) {
      return 1;
    }
    uVar11 = (ulonglong)local_118;
    param_1 = local_138;
  }
  bVar17 = (byte)uVar11;
  uVar10 = FUN_1400a6ea0();
  uVar9 = FUN_1402a5bcc(uVar10,(longlong)param_4 & 0xffff,0);
  uVar11 = FUN_1400a20d8();
  lVar18 = (longlong)param_4 * 0x378 + *(longlong *)(uVar11 + 8);
  if (lVar18 == 0) {
    return uVar11;
  }
  fVar20 = 0.0;
  local_128 = local_128 & 0xffffffff00000000;
  if ((*(int *)(lVar18 + 0x58) == 4) || (*(int *)(lVar18 + 0x58) == 7)) {
    lVar12 = FUN_1400a2050();
    fVar20 = (float)(*(uint *)(lVar12 + 0x2ec) / 200 & 1);
LAB_1400e2b1e:
    local_128 = CONCAT44(local_128._4_4_,fVar20);
  }
  else if (*(int *)(lVar18 + 0x58) == 0x16) {
    lVar12 = FUN_1400a2050();
    fVar20 = (float)((*(uint *)(lVar12 + 0x2ec) / 200 & 1) * 2);
    goto LAB_1400e2b1e;
  }
  if ((*(int *)(lVar18 + 0x58) == 0x19) && (0xe0 < (param_5 & 0xff))) {
    DAT_14040a8b0 = DAT_14040a8b0 + 212708.0;
    uVar6 = FUN_1400d9bdc((int)(float)*(int *)(lVar18 + 0x10c));
    param_5 = FUN_1400905d4(uVar6,param_5,0x3f800000);
  }
  if ((*(int *)(*(longlong *)(param_1 + 8) + 0x15e4) != 0) && (0xe0 < (param_5 & 0xff))) {
    param_5 = *(uint *)(*(longlong *)(param_1 + 8) + 0x15ec);
    DAT_14040a8b0 = DAT_14040a8b0 + 256667.0;
  }
  if (((param_4 == 0x334) || (param_4 == 0x78e)) || (param_4 == 0x1df6)) {
    fVar21 = (float)FUN_14009045c(0x708);
    param_2 = param_2 - (fVar21 * 2.0 + 20.0) * *(float *)(param_1 + 0x48);
    DAT_14040a8b0 = DAT_14040a8b0 + 215125.0;
    fVar21 = (float)FUN_14009045c(1000);
    param_3 = param_3 - (fVar21 * 4.0 + 26.0) * *(float *)(param_1 + 0x4c);
    local_110 = 0.0;
    local_10c = 0.0;
    local_148 = *(float *)(param_1 + 0x48);
    local_144 = *(float *)(param_1 + 0x4c);
    local_138 = (undefined1 *)CONCAT44(param_3,param_2);
    uVar1 = *(undefined1 *)(lVar18 + 0x61);
    bVar17 = *(byte *)(lVar18 + 0x60);
    uVar10 = FUN_1401b4b80();
    local_150 = 0;
    local_158 = param_6;
    local_160 = &local_110;
    local_168 = 0.0;
    local_170 = param_5;
    local_178._0_4_ = 1;
    local_180 = &local_148;
    local_188 = (float *)&local_138;
    FUN_1402a70d8(uVar10,uVar9,(uint)bVar17 + (int)fVar20,uVar1);
    DAT_14040a8ac = DAT_14040a8ac + 1;
    local_110 = 0.0;
    local_10c = 0.0;
    local_148 = *(float *)(param_1 + 0x48);
    local_144 = *(float *)(param_1 + 0x4c);
    local_138 = (undefined1 *)CONCAT44(param_3,local_148 * 35.0 + param_2);
    uVar1 = *(undefined1 *)(lVar18 + 0x61);
    bVar17 = *(byte *)(lVar18 + 0x60);
    uVar10 = FUN_1401b4b80();
    local_150 = 0;
    local_158 = param_6;
    local_160 = &local_110;
    local_168 = 0.0;
    local_170 = param_5;
    local_178 = (undefined8 *)CONCAT44(local_178._4_4_,1);
    local_180 = &local_148;
    local_188 = (float *)&local_138;
    uVar9 = FUN_1402a70d8(uVar10,uVar9,(uint)bVar17 + (int)fVar20,uVar1);
    DAT_14040a8b0 = DAT_14040a8b0 + 193496.0;
    return uVar9;
  }
  if (param_4 != 0x218a) {
    if (param_4 == 0x2168) {
      DAT_14040a8b0 = DAT_14040a8b0 + 2.0;
      fVar20 = *(float *)(*(longlong *)(param_1 + 8) + 0x123c);
      if (0.0 <= fVar20) {
        if (fVar20 <= 0.0) {
          if (*(float *)(*(longlong *)(param_1 + 8) + 0x1238) == 0.0) {
            fVar20 = (float)FUN_1400904a4();
            iVar5 = (int)((fVar20 * 0.5 + 0.5) * 4.0);
            if (iVar5 == 4) {
              iVar5 = 3;
              DAT_14040a8ac = DAT_14040a8ac + 0x1c;
            }
          }
          else {
            lVar12 = FUN_1400a2050();
            iVar5 = (*(uint *)(lVar12 + 0x2ec) / 200 & 1) + 2;
          }
        }
        else {
          iVar5 = 5;
          DAT_14040a8b0 = DAT_14040a8b0 + 17659.4;
          iVar7 = FUN_14008c41c();
          if (iVar7 == 0) {
            DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
            lVar12 = *(longlong *)(param_1 + 8);
            local_144 = *(float *)(lVar12 + 0x1254) + *(float *)(lVar12 + 0x1234) + 0.0;
            local_148 = (*(float *)(lVar12 + 0x1230) + *(float *)(lVar12 + 0x1250)) - 16.0;
            lVar12 = FUN_1401b4b9c();
            local_188 = (float *)((ulonglong)local_188 & 0xffffffffffffff00);
            FUN_14019c228(lVar12 + 200,0xfb,&local_148,0x43340000);
            lVar12 = *(longlong *)(param_1 + 8);
            local_144 = *(float *)(lVar12 + 0x1254) + *(float *)(lVar12 + 0x1234) + 0.0;
            local_148 = *(float *)(lVar12 + 0x1250) + *(float *)(lVar12 + 0x1230) + 16.0;
            lVar12 = FUN_1401b4b9c();
            local_188 = (float *)((ulonglong)local_188 & 0xffffffffffffff00);
            FUN_14019c228(lVar12 + 200,0xfb,&local_148,0x43340000);
            if (DAT_14040a8b0 < 126.721) {
              DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
            }
          }
        }
      }
      else {
        iVar5 = 4;
        iVar7 = FUN_14008c41c();
        if (iVar7 == 0) {
          lVar12 = *(longlong *)(param_1 + 8);
          local_144 = *(float *)(lVar12 + 0x1234) + *(float *)(lVar12 + 0x1254) + 0.0;
          local_148 = (*(float *)(lVar12 + 0x1250) + *(float *)(lVar12 + 0x1230)) - 16.0;
          lVar12 = FUN_1401b4b9c();
          local_188 = (float *)((ulonglong)local_188 & 0xffffffffffffff00);
          FUN_14019c228(lVar12 + 200,0xfb,&local_148,0);
          lVar12 = *(longlong *)(param_1 + 8);
          local_144 = *(float *)(lVar12 + 0x1254) + *(float *)(lVar12 + 0x1234) + 0.0;
          local_148 = *(float *)(lVar12 + 0x1230) + *(float *)(lVar12 + 0x1250) + 16.0;
          lVar12 = FUN_1401b4b9c();
          local_188 = (float *)((ulonglong)local_188 & 0xffffffffffffff00);
          FUN_14019c228(lVar12 + 200,0xfb,&local_148,0);
        }
      }
      local_148 = 0.0;
      local_144 = 0.0;
      local_138 = *(undefined1 **)(param_1 + 0x48);
      local_128 = CONCAT44(param_3 - *(float *)(param_1 + 0x4c) * 36.0,
                           param_2 - (float)(int)((-(uint)(param_6 != '\0') & 0xfffffffe) + 0x11) *
                                     *(float *)(param_1 + 0x48));
      uVar1 = *(undefined1 *)(lVar18 + 0x61);
      bVar17 = *(byte *)(lVar18 + 0x60);
      uVar10 = FUN_1401b4b80();
      local_150 = 0;
      local_158 = param_6;
      local_160 = &local_148;
      local_168 = 0.0;
      local_170 = param_5;
      local_178 = (undefined8 *)CONCAT44(local_178._4_4_,6);
      local_180 = (float *)&local_138;
      local_188 = (float *)&local_128;
      FUN_1402a70d8(uVar10,uVar9,(uint)bVar17 + iVar5,uVar1);
      uVar16 = local_118;
      if (*(longlong *)(lVar18 + 0xf8) != 0) {
        local_138 = &local_c8;
        local_b0 = 0xf;
        local_b8 = 0;
        local_c8 = 0;
        FUN_140004d38(&local_c8,lVar18 + 0xe8,0,0xffffffffffffffff);
        uVar10 = FUN_1400a6e18();
        uVar10 = FUN_1400a5b5c(uVar10,&local_e8,&local_c8);
        uVar16 = 2;
        local_118 = 2;
        uVar13 = FUN_140008a6c();
        uVar9 = FUN_14006970c(uVar13,uVar10,0);
        if (uVar9 != 0) {
          bVar3 = true;
          goto LAB_1400e34b3;
        }
      }
      bVar3 = false;
LAB_1400e34b3:
      if ((uVar16 & 2) != 0) {
        if (0xf < local_d0) {
          FUN_140004184(CONCAT71(uStack_e7,local_e8),local_d0 + 1,1);
        }
        local_d0 = 0xf;
        local_d8 = 0;
        local_e8 = 0;
      }
      if (bVar3) {
        if (*(float *)(uVar9 + 0x88) != 64.0) {
          DAT_14040a8b0 = DAT_14040a8b0 + 130428.0;
          FUN_140080d10(uVar9,0);
          FUN_1400824f4(uVar9,0x40,0x40);
        }
        local_148 = 0.0;
        local_144 = 0.0;
        local_138 = *(undefined1 **)(param_1 + 0x48);
        local_128 = CONCAT44(param_3 - *(float *)(param_1 + 0x4c) * 24.0,
                             param_2 - *(float *)(param_1 + 0x48) * 0.0);
        iVar5 = (int)*(float *)(*(longlong *)(param_1 + 8) + 0x15dc) / 2;
        uVar16 = (int)*(float *)(*(longlong *)(param_1 + 8) + 0x15dc) & 0x80000001;
        if ((int)uVar16 < 0) {
          uVar16 = (uVar16 - 1 | 0xfffffffe) + 1;
        }
        uVar10 = FUN_1401b4b80();
        local_150 = 0;
        local_158 = 0;
        local_160 = &local_148;
        local_168 = 0.0;
        local_170 = param_5;
        local_178._0_4_ = 8;
        local_180 = (float *)&local_138;
        local_188 = (float *)&local_128;
        FUN_1402a70d8(uVar10,uVar9,uVar16,iVar5);
        local_148 = 0.0;
        local_144 = 0.0;
        local_138 = *(undefined1 **)(param_1 + 0x48);
        local_128 = CONCAT44(param_3 - *(float *)(param_1 + 0x4c) * 24.0,
                             *(float *)(param_1 + 0x48) * 0.0 + param_2);
        uVar10 = FUN_1401b4b80();
        local_150 = 0;
        local_158 = '\x01';
        local_160 = &local_148;
        local_168 = 0.0;
        local_170 = param_5;
        local_178 = (undefined8 *)CONCAT44(local_178._4_4_,6);
        local_180 = (float *)&local_138;
        local_188 = (float *)&local_128;
        FUN_1402a70d8(uVar10,uVar9,uVar16,iVar5);
      }
      uVar9 = FUN_14008c41c(0x12);
      if ((int)uVar9 != 0) {
        return uVar9;
      }
      lVar18 = *(longlong *)(param_1 + 8);
      local_148 = (*(float *)(lVar18 + 0x1230) + *(float *)(lVar18 + 0x1250)) - 16.0;
      local_144 = *(float *)(lVar18 + 0x1234) + *(float *)(lVar18 + 0x1254) + 0.0;
      lVar18 = FUN_1401b4b9c();
      local_188 = (float *)((ulonglong)local_188 & 0xffffffffffffff00);
      FUN_14019c228(lVar18 + 200,0xfb,&local_148,0);
      lVar18 = *(longlong *)(param_1 + 8);
      local_148 = *(float *)(lVar18 + 0x1230) + *(float *)(lVar18 + 0x1250) + 16.0;
      local_144 = *(float *)(lVar18 + 0x1254) + *(float *)(lVar18 + 0x1234) + 0.0;
      lVar18 = FUN_1401b4b9c();
      local_188 = (float *)((ulonglong)local_188 & 0xffffffffffffff00);
      uVar9 = FUN_14019c228(lVar18 + 200,0xfb,&local_148,0);
      return uVar9;
    }
    if (((param_4 == 0x6f8) || (param_4 == 0x205e)) || ((param_4 == 0x1e9a || (param_4 == 0x1e36))))
    {
      fVar20 = *(float *)(*(longlong *)(param_1 + 8) + 0x15dc);
      if (param_4 == 0x6f8) {
        uVar9 = *(ulonglong *)(param_1 + 0xd0);
      }
      else {
        uVar16 = local_118;
        if (((param_4 == 0x1e9a) || (param_4 == 0x1e36)) && (*(longlong *)(lVar18 + 0xf8) != 0)) {
          local_138 = &local_c8;
          local_b0 = 0xf;
          local_b8 = 0;
          local_c8 = 0;
          FUN_140004d38(&local_c8,lVar18 + 0xe8,0,0xffffffffffffffff);
          uVar10 = FUN_1400a6e18();
          uVar10 = FUN_1400a5b5c(uVar10,&local_e8,&local_c8);
          uVar16 = 4;
          local_118 = 4;
          uVar13 = FUN_140008a6c();
          uVar9 = FUN_14006970c(uVar13,uVar10,0);
          if (uVar9 == 0) goto LAB_1400e428c;
          bVar3 = true;
        }
        else {
LAB_1400e428c:
          bVar3 = false;
        }
        if ((uVar16 & 4) != 0) {
          if (0xf < local_d0) {
            FUN_140004184(CONCAT71(uStack_e7,local_e8),local_d0 + 1,1);
          }
          local_d0 = 0xf;
          local_d8 = 0;
          local_e8 = 0;
        }
        if (bVar3) {
          if (*(float *)(uVar9 + 0x88) != 64.0) {
            FUN_140080d10(uVar9,0);
            if (DAT_14040a8b0 < 144.054) {
              DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
            }
            FUN_1400824f4(uVar9,0x40,0x40);
          }
        }
        else {
          uVar9 = *(ulonglong *)(param_1 + 0xd8);
        }
      }
      DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
      local_110 = 0.0;
      local_10c = 0.0;
      local_148 = *(float *)(param_1 + 0x48);
      local_144 = *(float *)(param_1 + 0x4c);
      local_138 = (undefined1 *)CONCAT44(param_3 - local_144 * 16.0,param_2 - local_148 * 7.0);
      uVar8 = (int)fVar20 / 2;
      uVar16 = (int)fVar20 & 0x80000001;
      if ((int)uVar16 < 0) {
        uVar16 = (uVar16 - 1 | 0xfffffffe) + 1;
      }
      uVar10 = FUN_1401b4b80();
      local_150 = 0;
      local_158 = 0;
      local_160 = &local_110;
      local_168 = 0.0;
      local_178._0_4_ = 8;
      local_180 = &local_148;
      local_188 = (float *)&local_138;
      local_170 = param_5;
      FUN_1402a70d8(uVar10,uVar9,uVar16,uVar8);
      DAT_14040a8b0 = DAT_14040a8b0 + 63192.3;
      local_110 = 0.0;
      local_10c = 0.0;
      local_148 = *(float *)(param_1 + 0x48);
      local_144 = *(float *)(param_1 + 0x4c);
      local_138 = (undefined1 *)CONCAT44(param_3 - local_144 * 16.0,local_148 * 7.0 + param_2);
      uVar10 = FUN_1401b4b80();
      local_178 = (undefined8 *)CONCAT44(local_178._4_4_,6);
      local_170 = param_5;
    }
    else {
      if ((param_4 != 0x11b6) && (param_4 != 0x21ac)) {
        if (param_4 == 0x20ae) {
          cVar4 = FUN_1400d5f0c(*(undefined8 *)(param_1 + 8),1);
          if ((cVar4 == '\0') &&
             (lVar12 = *(longlong *)(param_1 + 8), fVar20 = 0.0,
             *(char *)(lVar12 + 0x1294) != '\x04')) {
            if (*(char *)(lVar12 + 0x125f) == '\0') {
              fVar20 = (float)(uint)(*(float *)(lVar12 + 0x123c) <= 0.0);
            }
            else {
              fVar20 = 1.4013e-45;
            }
          }
          param_2 = param_2 - *(float *)(param_1 + 0x48) * 20.0;
          local_148 = 0.0;
          local_144 = 0.0;
          local_138 = *(undefined1 **)(param_1 + 0x48);
          local_128 = CONCAT44(param_3,param_2);
          uVar1 = *(undefined1 *)(lVar18 + 0x61);
          bVar17 = *(byte *)(lVar18 + 0x60);
          uVar10 = FUN_1401b4b80();
          local_150 = 0;
          local_158 = 0;
          local_160 = &local_148;
          local_168 = 0.0;
          local_170 = param_5;
          local_178._0_4_ = 2;
          local_180 = (float *)&local_138;
          local_188 = (float *)&local_128;
          FUN_1402a70d8(uVar10,uVar9,(uint)bVar17 + (int)fVar20,uVar1);
          local_148 = 0.0;
          local_144 = 0.0;
          local_138 = *(undefined1 **)(param_1 + 0x48);
          local_128 = CONCAT44(param_3,param_2 + *(float *)(param_1 + 0x48) * 40.0);
          bVar17 = *(byte *)(lVar18 + 0x61);
          uVar16 = (uint)*(byte *)(lVar18 + 0x60) + (int)fVar20;
          uVar10 = FUN_1401b4b80();
          local_158 = '\x01';
          local_168 = 0.0;
          local_170 = param_5;
          local_178 = (undefined8 *)CONCAT44(local_178._4_4_,2);
        }
        else {
          if ((param_4 == 0x206e) || (param_4 == 0x2074)) {
            param_2 = param_2 - *(float *)(param_1 + 0x48) * 20.0;
            local_110 = 0.0;
            local_10c = 0.0;
            local_148 = *(float *)(param_1 + 0x48);
            local_144 = *(float *)(param_1 + 0x4c);
            local_138 = (undefined1 *)CONCAT44(param_3,param_2);
            uVar1 = *(undefined1 *)(lVar18 + 0x61);
            bVar17 = *(byte *)(lVar18 + 0x60);
            uVar10 = FUN_1401b4b80();
            local_150 = 0;
            local_158 = 0;
            local_160 = &local_110;
            local_168 = 0.0;
            local_170 = param_5;
            local_178._0_4_ = 2;
            local_180 = &local_148;
            local_188 = (float *)&local_138;
            FUN_1402a70d8(uVar10,uVar9,(uint)bVar17 + (int)fVar20,uVar1);
            param_2 = param_2 + *(float *)(param_1 + 0x48) * 40.0;
            DAT_14040a8ac = DAT_14040a8ac + 0x61;
            local_110 = 0.0;
            local_10c = 0.0;
            local_148 = *(float *)(param_1 + 0x48);
            local_144 = *(float *)(param_1 + 0x4c);
            local_138 = (undefined1 *)CONCAT44(param_3,param_2);
            uVar1 = *(undefined1 *)(lVar18 + 0x61);
            bVar17 = *(byte *)(lVar18 + 0x60);
            uVar10 = FUN_1401b4b80();
            local_150 = 0;
            local_158 = 1;
            local_160 = &local_110;
            local_168 = 0.0;
            local_170 = param_5;
            local_178 = (undefined8 *)CONCAT44(local_178._4_4_,2);
            local_180 = &local_148;
            local_188 = (float *)&local_138;
            uVar9 = FUN_1402a70d8(uVar10,uVar9,(uint)bVar17 + (int)fVar20,uVar1);
            if (param_4 != 0x206e) {
              return uVar9;
            }
            if (*(longlong *)(*(ulonglong *)(param_1 + 8) + 0x15d0) == 0) {
              return *(ulonglong *)(param_1 + 8);
            }
            iVar5 = FUN_1402d3d58();
            if ((iVar5 == (iVar5 / 0x1e) * 0x1e) ||
               (cVar4 = FUN_140246ec8(*(undefined8 *)(*(longlong *)(param_1 + 8) + 0x15d0)),
               cVar4 != '\0')) {
              lVar18 = FUN_1401b4b9c();
              uVar6 = FUN_14008c478();
              local_170 = 0;
              local_178 = (undefined8 *)((ulonglong)local_178 & 0xffffffff00000000);
              local_180 = (float *)((ulonglong)local_180 & 0xffffffff00000000);
              local_188 = (float *)CONCAT44(local_188._4_4_,uVar6);
              FUN_14019a410(lVar18 + 200,0x14,param_2,param_3 - *(float *)(param_1 + 0x4c) * 10.0);
            }
            iVar5 = FUN_1402d3d58();
            if ((iVar5 != (iVar5 / 0x1e) * 0x1e) &&
               (uVar9 = FUN_140246ec8(*(undefined8 *)(*(longlong *)(param_1 + 8) + 0x15d0)),
               (char)uVar9 == '\0')) {
              return uVar9;
            }
            DAT_14040a8ac = DAT_14040a8ac + 0x30;
            lVar18 = FUN_1401b4b9c();
            uVar6 = FUN_14008c478();
            local_170 = 0;
            local_178 = (undefined8 *)((ulonglong)local_178 & 0xffffffff00000000);
            local_180 = (float *)((ulonglong)local_180 & 0xffffffff00000000);
            local_188 = (float *)CONCAT44(local_188._4_4_,uVar6);
            uVar9 = FUN_14019a410(lVar18 + 200,0x14,param_2 - *(float *)(param_1 + 0x48) * 30.0,
                                  param_3 - *(float *)(param_1 + 0x4c) * 10.0);
            return uVar9;
          }
          if (param_4 != 0x7a6) goto LAB_1400e3ae8;
          if ((param_5 & 0xff) < 0xe1) {
            return (ulonglong)(param_5 & 0xff);
          }
          param_3 = param_3 - *(float *)(param_1 + 0x4c) * 16.0;
          local_148 = 0.0;
          local_144 = 0.0;
          local_138 = *(undefined1 **)(param_1 + 0x48);
          local_128 = CONCAT44(param_3,param_2);
          fVar21 = (float)FUN_14009045c(4000);
          uVar1 = *(undefined1 *)(lVar18 + 0x61);
          bVar17 = *(byte *)(lVar18 + 0x60);
          uVar10 = FUN_1401b4b80();
          local_150 = 0;
          local_158 = param_6;
          local_160 = &local_148;
          local_170 = param_5;
          local_178._0_4_ = 1;
          local_180 = (float *)&local_138;
          local_188 = (float *)&local_128;
          local_168 = fVar21 * 10.0 + 5.0;
          FUN_1402a70d8(uVar10,uVar9,(uint)bVar17 + (int)fVar20,uVar1);
          local_148 = 0.0;
          local_144 = 0.0;
          local_138 = (undefined1 *)
                      CONCAT44(*(float *)(param_1 + 0x4c) * 1.3,*(float *)(param_1 + 0x48) * 1.3);
          local_128 = CONCAT44(param_3,param_2);
          uVar10 = FUN_1400a2050();
          uVar6 = FUN_1400077e8(uVar10);
          iVar5 = FUN_140008a88(uVar6);
          fVar21 = (float)FUN_140091658(4000,iVar5 + 100);
          bVar17 = *(byte *)(lVar18 + 0x61);
          uVar16 = (uint)*(byte *)(lVar18 + 0x60) + (int)fVar20;
          uVar10 = FUN_1401b4b80();
          local_170 = 0xffffff80;
          local_178 = (undefined8 *)CONCAT44(local_178._4_4_,1);
          local_168 = fVar21 * 10.0 + 5.0;
          local_158 = param_6;
        }
        local_160 = &local_148;
        local_180 = (float *)&local_138;
        local_188 = (float *)&local_128;
        uVar8 = (uint)bVar17;
        goto LAB_1400e30a6;
      }
      cVar4 = FUN_1400d5f0c(*(undefined8 *)(param_1 + 8),1);
      if (cVar4 == '\0') {
        lVar12 = *(longlong *)(param_1 + 8);
        if (*(char *)(lVar12 + 0x1294) == '\x04') {
          fVar20 = 0.0;
        }
        else if (*(char *)(lVar12 + 0x125f) == '\0') {
          fVar20 = (float)(uint)(*(float *)(lVar12 + 0x123c) <= 0.0);
        }
        else {
          fVar20 = 1.4013e-45;
        }
      }
      param_2 = param_2 - *(float *)(param_1 + 0x48) * 20.0;
      local_110 = 0.0;
      local_10c = 0.0;
      local_148 = *(float *)(param_1 + 0x48);
      local_144 = *(float *)(param_1 + 0x4c);
      local_138 = (undefined1 *)CONCAT44(param_3,param_2);
      uVar1 = *(undefined1 *)(lVar18 + 0x61);
      bVar17 = *(byte *)(lVar18 + 0x60);
      uVar10 = FUN_1401b4b80();
      local_150 = 0;
      local_158 = 0;
      local_160 = &local_110;
      local_168 = 0.0;
      local_170 = param_5;
      local_178._0_4_ = 2;
      local_180 = &local_148;
      local_188 = (float *)&local_138;
      FUN_1402a70d8(uVar10,uVar9,(uint)bVar17 + (int)fVar20 * 2,uVar1);
      local_110 = 0.0;
      local_10c = 0.0;
      local_148 = *(float *)(param_1 + 0x48);
      local_144 = *(float *)(param_1 + 0x4c);
      local_138 = (undefined1 *)CONCAT44(param_3,param_2 + *(float *)(param_1 + 0x48) * 40.0);
      bVar17 = *(byte *)(lVar18 + 0x61);
      uVar16 = (uint)*(byte *)(lVar18 + 0x60) + (int)fVar20 * 2;
      uVar10 = FUN_1401b4b80();
      local_170 = param_5;
      local_178 = (undefined8 *)CONCAT44(local_178._4_4_,2);
      uVar8 = (uint)bVar17;
    }
    local_160 = &local_110;
    local_158 = '\x01';
    local_168 = 0.0;
    local_180 = &local_148;
    local_188 = (float *)&local_138;
    goto LAB_1400e30a6;
  }
  if ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) != 0) {
LAB_1400e3ae8:
    local_118 = param_5;
    if (((*(uint *)(lVar18 + 0x58) < 0x28) &&
        ((0xc008500000U >> ((longlong)*(int *)(lVar18 + 0x58) & 0x3fU) & 1) != 0)) &&
       (0xe0 < (param_5 & 0xff))) {
      uVar10 = FUN_1400a20d8();
      local_138 = (undefined1 *)FUN_140278860(uVar10,param_4 + 1);
      local_118 = FUN_1400905d4(*(undefined4 *)(local_138 + 0xc4),*(undefined4 *)(param_1 + 0x2c),
                                0x3f800000);
    }
    if (param_4 == 0xdb8) {
      param_3 = param_3 + 8.0;
      DAT_14040a8ac = DAT_14040a8ac + 0x5d;
    }
    else if (param_4 == 0x1cf8) {
      local_178 = &local_128;
      local_180 = local_100;
      local_188 = local_f8;
      FUN_1400f03e4(param_1,lVar18,param_1 + 0x48,param_6);
      DAT_14040a8ac = DAT_14040a8ac + 0x5c;
      param_3 = local_100[0];
      param_2 = local_f8[0];
      fVar20 = (float)local_128;
    }
    local_148 = 0.0;
    local_144 = 0.0;
    local_128 = *(ulonglong *)(param_1 + 0x48);
    uVar1 = *(undefined1 *)(lVar18 + 0x61);
    bVar17 = *(byte *)(lVar18 + 0x60);
    local_110 = param_2;
    local_10c = param_3;
    uVar10 = FUN_1401b4b80();
    local_150 = 0;
    local_158 = param_6;
    local_160 = &local_148;
    local_168 = 0.0;
    local_170 = local_118;
    local_178._0_4_ = 2;
    local_180 = (float *)&local_128;
    local_188 = &local_110;
    uVar11 = FUN_1402a70d8(uVar10,uVar9,(uint)bVar17 + (int)fVar20,uVar1);
    if (DAT_14040a8b0 < 163.087) {
      uVar11 = (ulonglong)(uint)(int)DAT_14040a8a8;
      DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
    }
    if (0x27 < *(uint *)(lVar18 + 0x58)) {
      return uVar11;
    }
    uVar11 = (ulonglong)*(int *)(lVar18 + 0x58);
    if ((0xc008500000U >> (uVar11 & 0x3f) & 1) == 0) {
      return uVar11;
    }
    if ((byte)param_5 < 0xe1) {
      return uVar11;
    }
    uVar6 = FUN_1400905d4(*(undefined4 *)(local_138 + 200),*(undefined4 *)(param_1 + 0x2c),
                          0x3f800000);
    DAT_14040a8b0 = DAT_14040a8b0 + 6.0;
    DAT_14040a8ac = DAT_14040a8ac + 0x18;
    local_110 = 0.0;
    local_10c = 0.0;
    local_148 = *(float *)(param_1 + 0x48);
    local_144 = *(float *)(param_1 + 0x4c);
    local_138 = (undefined1 *)CONCAT44(param_3,param_2);
    uVar1 = *(undefined1 *)(lVar18 + 0x61);
    bVar17 = *(byte *)(lVar18 + 0x60);
    uVar10 = FUN_1401b4b80();
    local_150 = 0;
    local_158 = param_6;
    local_160 = &local_110;
    local_168 = 0.0;
    local_178 = (undefined8 *)CONCAT44(local_178._4_4_,2);
    local_180 = &local_148;
    local_188 = (float *)&local_138;
    local_170 = uVar6;
    FUN_1402a70d8(uVar10,uVar9,(uint)bVar17 + (int)fVar20 + 1U,uVar1);
    iVar5 = FUN_1402d3d58();
    if (iVar5 % 100 != 0x55) {
      return (longlong)iVar5 * 0x51eb851f & 0xffffffff;
    }
    DAT_14040a8b0 = DAT_14040a8b0 + (float)(int)DAT_14040a8a8;
    return (ulonglong)(uint)(int)DAT_14040a8a8;
  }
  fVar20 = (float)FUN_1400ac9f4(*(longlong *)(param_1 + 8),1);
  param_3 = param_3 - fVar20 * *(float *)(param_1 + 0x4c);
  uVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
  if (*(short *)(uVar11 + 4) == 0x1896) {
    param_3 = param_3 + *(float *)(param_1 + 0x4c) * 3.0;
  }
  if (*(longlong *)(lVar18 + 0xf8) == 0) {
LAB_1400e2cb9:
    bVar3 = false;
  }
  else {
    local_138 = &local_e8;
    local_d0 = 0xf;
    local_d8 = 0;
    local_e8 = 0;
    FUN_140004d38(&local_e8,lVar18 + 0xe8,0,0xffffffffffffffff);
    uVar10 = FUN_1400a6e18();
    uVar10 = FUN_1400a5b5c(uVar10,&local_c8,&local_e8);
    bVar17 = 1;
    local_118 = 1;
    uVar13 = FUN_140008a6c();
    uVar11 = FUN_14006970c(uVar13,uVar10,0);
    uVar9 = uVar11;
    bVar3 = true;
    if (uVar11 == 0) goto LAB_1400e2cb9;
  }
  if ((bVar17 & 1) != 0) {
    if (0xf < local_b0) {
      uVar11 = FUN_140004184(CONCAT71(uStack_c7,local_c8),local_b0 + 1,1);
    }
    local_b0 = 0xf;
    local_b8 = 0;
    local_c8 = 0;
  }
  if (!bVar3) {
    return uVar11;
  }
  if (*(float *)(uVar9 + 0x88) != 64.0) {
    if (DAT_14040a8b0 < 15.8064) {
      DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
    }
    FUN_140080d10(uVar9,0);
    FUN_1400824f4(uVar9,0x40,0x40);
    DAT_14040a8b0 = DAT_14040a8b0 + 1.0;
  }
  iVar5 = DAT_14040a8ac + 1;
  lVar18 = *(longlong *)(param_1 + 8);
  if (*(float *)(lVar18 + 0x123c) <= 0.0) {
    if (0.0 <= *(float *)(lVar18 + 0x123c)) {
      uVar16 = 0;
      if (*(char *)(lVar18 + 0x1294) == '\x04') {
        uVar8 = 2;
      }
      else {
        DAT_14040a8ac = iVar5;
        if (*(float *)(lVar18 + 0x1238) == 0.0) {
          DAT_14040a8b0 = DAT_14040a8b0 + 4.0;
          uVar10 = FUN_1400a20d8();
          lVar18 = FUN_140278860(uVar10,0x218a);
          uVar16 = *(int *)(lVar18 + 0x10c) * 2;
          if (uVar16 == 0) {
            uVar16 = 1;
          }
          uVar10 = FUN_1400a2050();
          uVar6 = FUN_1400077e8(uVar10);
          uVar11 = FUN_140008a88(uVar6);
          uVar16 = (uint)((uVar11 & 0xffffffff) / (ulonglong)uVar16) & 1;
          iVar5 = DAT_14040a8ac;
          uVar8 = 1;
        }
        else {
          uVar10 = FUN_1400a20d8();
          lVar18 = FUN_140278860(uVar10,0x218a);
          uVar11 = (ulonglong)*(uint *)(lVar18 + 0x10c);
          if (*(uint *)(lVar18 + 0x10c) == 0) {
            uVar11 = 1;
          }
          uVar10 = FUN_1400a2050();
          uVar6 = FUN_1400077e8(uVar10);
          uVar14 = FUN_140008a88(uVar6);
          uVar16 = (uint)((uVar14 & 0xffffffff) / uVar11) & 3;
          uVar19 = 0;
          iVar5 = FUN_14008c41c(4,(uVar14 & 0xffffffff) % uVar11);
          if (iVar5 == 0) {
            lVar18 = FUN_1401b4b9c();
            local_170 = 0;
            local_178 = (undefined8 *)((ulonglong)local_178 & 0xffffffff00000000);
            local_180 = (float *)((ulonglong)local_180 & 0xffffffff00000000);
            local_188 = (float *)CONCAT44(local_188._4_4_,(float)(param_6 == '\0') * 180.0);
            FUN_14019a410(lVar18 + 200,0x14,param_2,param_3);
          }
          iVar5 = DAT_14040a8ac;
          uVar8 = 0;
          if ((*(char *)(*(longlong *)(param_1 + 8) + 0x125f) != '\0') &&
             (iVar7 = FUN_14008c41c(4), iVar5 = DAT_14040a8ac, uVar8 = uVar19, iVar7 == 0)) {
            local_138 = (undefined1 *)CONCAT44(param_3,param_2 - *(float *)(param_1 + 0x48) * 16.0);
            lVar18 = FUN_1401b4b9c();
            local_188 = (float *)((ulonglong)local_188 & 0xffffffffffffff00);
            uVar6 = FUN_14019c228(lVar18 + 200,0xdd,&local_138,0);
            lVar18 = FUN_1401b4b9c();
            lVar18 = FUN_14019c8c8(lVar18 + 200,uVar6);
            if (lVar18 != 0) {
              fVar20 = *(float *)(*(longlong *)(param_1 + 8) + 0x123c);
              *(float *)(lVar18 + 0x58) = *(float *)(*(longlong *)(param_1 + 8) + 0x1238) * 0.5;
              *(float *)(lVar18 + 0x5c) = fVar20 * 0.5;
              DAT_14040a8ac = DAT_14040a8ac + 0x23;
            }
            local_138 = (undefined1 *)CONCAT44(param_3,*(float *)(param_1 + 0x48) * 16.0 + param_2);
            lVar18 = FUN_1401b4b9c();
            local_188 = (float *)((ulonglong)local_188 & 0xffffffffffffff00);
            uVar6 = FUN_14019c228(lVar18 + 200,0xdd,&local_138,0);
            lVar18 = FUN_1401b4b9c();
            lVar18 = FUN_14019c8c8(lVar18 + 200,uVar6);
            iVar5 = DAT_14040a8ac + 1;
            if (lVar18 != 0) {
              DAT_14040a8ac = DAT_14040a8ac + 0x35;
              fVar20 = *(float *)(*(longlong *)(param_1 + 8) + 0x123c);
              *(float *)(lVar18 + 0x58) = *(float *)(*(longlong *)(param_1 + 8) + 0x1238) * 0.5;
              *(float *)(lVar18 + 0x5c) = fVar20 * 0.5;
              iVar5 = DAT_14040a8ac;
            }
          }
        }
      }
    }
    else {
      uVar16 = 3;
      iVar5 = DAT_14040a8ac + 2;
      uVar8 = 1;
    }
  }
  else {
    uVar16 = 2;
    local_100[0] = 1.4013e-45;
    uVar8 = 1;
  }
  DAT_14040a8ac = iVar5;
  local_138 = (undefined1 *)0x0;
  local_128 = *(ulonglong *)(param_1 + 0x48);
  local_148 = *(float *)(param_1 + 0x48) * 32.0 + param_2;
  local_144 = param_3 - *(float *)(param_1 + 0x4c) * 32.0;
  uVar10 = FUN_1401b4b80();
  local_158 = param_6;
  local_160 = (float *)&local_138;
  local_168 = 0.0;
  local_170 = param_5;
  local_178 = (undefined8 *)CONCAT44(local_178._4_4_,8);
  local_180 = (float *)&local_128;
  local_188 = &local_148;
LAB_1400e30a6:
  local_150 = 0;
  uVar9 = FUN_1402a70d8(uVar10,uVar9,uVar16,uVar8);
  return uVar9;
}


