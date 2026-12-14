/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1402b8488(longlong param_1,int param_2,float *param_3,float *param_4,byte param_5,
                  float param_6,char param_7,uint param_8,longlong param_9,char param_10,
                  char param_11,char param_12)

{
  float fVar1;
  undefined1 uVar2;
  byte bVar3;
  uint uVar4;
  char cVar5;
  ushort uVar6;
  uint uVar7;
  undefined4 uVar8;
  int iVar9;
  longlong lVar10;
  undefined8 uVar11;
  undefined8 uVar12;
  float *pfVar13;
  longlong lVar14;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *pbVar15;
  uint uVar16;
  int iVar17;
  ulonglong uVar18;
  ulonglong uVar19;
  uint *puVar20;
  float fVar21;
  float fVar22;
  undefined4 uVar23;
  undefined1 auStack_1e8 [32];
  float *local_1c8;
  float *local_1c0;
  undefined4 local_1b8;
  undefined8 local_1b0;
  undefined8 local_1a8;
  float *local_1a0;
  undefined1 local_198;
  undefined1 local_190;
  float local_188;
  float local_184;
  float local_178;
  float local_174;
  float local_168;
  float local_164;
  int local_158;
  undefined8 local_150;
  float local_140 [2];
  undefined8 local_138;
  undefined8 local_128;
  longlong local_118;
  float local_110 [2];
  undefined8 local_108;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_100;
  undefined7 uStack_ff;
  undefined8 local_f0;
  ulonglong local_e8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_e0;
  undefined7 uStack_df;
  undefined8 local_d0;
  ulonglong local_c8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_c0 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_a0 [32];
  ulonglong local_80;

  local_108 = 0xfffffffffffffffe;
  local_80 = DAT_1403fff60 ^ (ulonglong)auStack_1e8;
  local_118 = param_9;
  if (param_2 < 1) {
    return;
  }
  uVar23 = 0;
  if (param_11 != '\0') {
    uVar23 = 0xc1200000;
  }
  local_158 = param_2;
  local_128 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)param_1;
  lVar10 = FUN_1400a20d8();
  puVar20 = (uint *)((longlong)param_2 * 0x378 + *(longlong *)(lVar10 + 8));
  if (param_6 < 0.1) {
    return;
  }
  if (param_9 != 0) {
    DAT_14050be8c = DAT_14050be8c + 1;
    local_150 = CONCAT44(*(float *)(param_9 + 0xc) + 8.0,*(float *)(param_9 + 8) + 8.0);
    lVar10 = FUN_14029f384(*(longlong *)(param_1 + 8) + 0x10,&local_150);
    if (((lVar10 != 0) && (*(int *)(lVar10 + 0x14) == 4)) && ((*(byte *)(lVar10 + 8) >> 6 & 1) == 0)
       ) {
      DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
      uVar6 = FUN_140292ca0(lVar10);
      lVar10 = FUN_1400a20d8();
      lVar10 = (ulonglong)uVar6 * 0x378 + *(longlong *)(lVar10 + 8);
      if (((lVar10 != 0) && (*(uint *)(lVar10 + 4) < 0x28)) &&
         ((0x8900000000U >> ((longlong)*(int *)(lVar10 + 4) & 0x3fU) & 1) != 0)) {
        return;
      }
    }
  }
  uVar18 = 0;
  if (((puVar20[1] == 0x13) && (param_2 != 0x263)) && (param_2 != 0x1167)) {
    local_128 = &local_e0;
    local_c8 = 0xf;
    local_d0 = 0;
    local_e0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_e0,"game/seed.rttex",0xf);
    uVar11 = FUN_1400a6e18();
    uVar11 = FUN_1400a5b5c(uVar11,&local_100,&local_e0);
    uVar12 = FUN_140008a6c();
    lVar10 = FUN_14006970c(uVar12,uVar11,0);
    if (0xf < local_e8) {
      FUN_140004184(CONCAT71(uStack_ff,local_100),local_e8 + 1,1);
    }
    local_e8 = 0xf;
    local_f0 = 0;
    local_100 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    if (*(int *)(lVar10 + 0x80) == 1) {
      FUN_1400824f4(lVar10,0x10,0x10);
      FUN_140080d10(lVar10,0);
    }
    if (DAT_14050be90 < 48.5955) {
      DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
    }
    uVar7 = param_8;
    if (param_8 == 0) {
      uVar7 = puVar20[0x31];
    }
    if (param_11 != '\0') {
      uVar7 = FUN_1400905d4(uVar7,0xffffffff,0x3f333333);
    }
    local_128 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)0x0;
    local_150 = CONCAT44(param_6,param_6);
    local_138 = CONCAT44(param_3[1] + param_4[1],*param_3 + *param_4);
    uVar16 = puVar20[0x30];
    uVar11 = FUN_1401b4b80();
    local_190 = 0;
    local_198 = 0;
    local_1a0 = (float *)&local_128;
    local_1a8 = (undefined *)CONCAT44(local_1a8._4_4_,uVar23);
    local_1b0 = CONCAT44(local_1b0._4_4_,uVar7);
    local_1b8 = 1;
    local_1c0 = (float *)&local_150;
    local_1c8 = (float *)&local_138;
    FUN_1402a70d8(uVar11,lVar10,(char)uVar16,0);
    if (param_8 == 0) {
      uVar8 = FUN_1400905d4(puVar20[0x32],0xffffffff,0x3f19999a);
      local_128 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)0x0;
      local_150 = CONCAT44(param_6,param_6);
      local_138 = CONCAT44(param_3[1] + param_4[1],*param_3 + *param_4);
      uVar2 = *(undefined1 *)((longlong)puVar20 + 0xc1);
      uVar11 = FUN_1401b4b80();
      local_1a0 = (float *)&local_128;
      local_1b0 = CONCAT44(local_1b0._4_4_,uVar8);
      local_1c0 = (float *)&local_150;
      local_1c8 = (float *)&local_138;
LAB_1402b8ab3:
      local_190 = 0;
      local_198 = 0;
      local_1a8 = (undefined *)CONCAT44(local_1a8._4_4_,uVar23);
      local_1b8 = 1;
      FUN_1402a70d8(uVar11,lVar10,uVar2,1);
    }
LAB_1402b9fff:
    if (param_11 != '\0') {
      return;
    }
  }
  else {
    if (puVar20[1] == 0x81) {
      DAT_14050be90 = DAT_14050be90 + 39325.2;
      local_128 = &local_e0;
      local_c8 = 0xf;
      local_d0 = 0;
      local_e0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(&local_e0,"game/rts.rttex",0xe);
      uVar11 = FUN_1400a6e18();
      uVar11 = FUN_1400a5b5c(uVar11,&local_100,&local_e0);
      uVar12 = FUN_140008a6c();
      lVar10 = FUN_14006970c(uVar12,uVar11,0);
      if (0xf < local_e8) {
        FUN_140004184(CONCAT71(uStack_ff,local_100),local_e8 + 1,1);
      }
      local_e8 = 0xf;
      local_f0 = 0;
      local_100 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      DAT_14050be8c = DAT_14050be8c + 1;
      if (*(int *)(lVar10 + 0x80) == 1) {
        FUN_1400824f4(lVar10,0x20,0x20);
        FUN_140080d10(lVar10,0);
      }
      uVar7 = *puVar20;
      uVar11 = FUN_1400a20d8();
      lVar14 = FUN_1402788a8(uVar11,uVar7 + 1);
      uVar7 = param_8;
      if (param_8 == 0) {
        uVar7 = *(uint *)(lVar14 + 0xc4);
      }
      local_128 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)lVar14;
      if (param_11 != '\0') {
        uVar7 = FUN_1400905d4(uVar7,0xffffffff,0x3f333333);
      }
      param_6 = param_6 * 0.5;
      local_150 = 0;
      local_138 = CONCAT44(param_6,param_6);
      local_174 = param_3[1] + param_4[1];
      local_178 = *param_3 + *param_4;
      uVar2 = *(undefined1 *)(lVar14 + 0xc0);
      uVar11 = FUN_1401b4b80();
      local_190 = 0;
      local_198 = 0;
      local_1a0 = (float *)&local_150;
      local_1a8 = (undefined *)CONCAT44(local_1a8._4_4_,uVar23);
      local_1b0 = CONCAT44(local_1b0._4_4_,uVar7);
      local_1b8 = 1;
      local_1c0 = (float *)&local_138;
      local_1c8 = &local_178;
      FUN_1402a70d8(uVar11,lVar10,uVar2,0);
      lVar14 = (longlong)local_128;
      if (param_8 == 0) {
        uVar8 = FUN_1400905d4(*(undefined4 *)((longlong)local_128 + 200),0xffffffff,0x3f19999a);
        DAT_14050be8c = DAT_14050be8c + 1;
        local_178 = 0.0;
        local_174 = 0.0;
        local_128 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                    CONCAT44(param_6,param_6);
        local_150 = CONCAT44(param_3[1] + param_4[1],*param_3 + *param_4);
        uVar2 = *(undefined1 *)(lVar14 + 0xc1);
        uVar11 = FUN_1401b4b80();
        local_1a0 = &local_178;
        local_1b0 = CONCAT44(local_1b0._4_4_,uVar8);
        local_1c0 = (float *)&local_128;
        local_1c8 = (float *)&local_150;
        goto LAB_1402b8ab3;
      }
      goto LAB_1402b9fff;
    }
    if ((param_7 == '\0') || ((*(ushort *)((longlong)puVar20 + 0x72) >> 0xb & 1) == 0)) {
      uVar11 = FUN_1400a6ea0();
      local_150 = FUN_1402a5bcc(uVar11,(longlong)param_2 & 0xffff,1);
      uVar7 = puVar20[0x19];
      if (uVar7 == 1) {
LAB_1402b8bb9:
        uVar18 = (ulonglong)(byte)puVar20[0x18];
LAB_1402b8bbe:
        uVar16 = (uint)*(byte *)((longlong)puVar20 + 0x61);
      }
      else {
        if (uVar7 != 2) {
          if (uVar7 == 3) {
LAB_1402b8b76:
            uVar18 = (ulonglong)((byte)puVar20[0x18] + 3);
          }
          else {
            if (uVar7 != 4) {
              if (uVar7 == 5) goto LAB_1402b8ba8;
              if (uVar7 == 6) goto LAB_1402b8bb9;
              uVar16 = 0;
              if ((6 < (int)uVar7) && (((int)uVar7 < 9 || (uVar16 = 0, uVar7 == 9))))
              goto LAB_1402b8b76;
              goto LAB_1402b8bc3;
            }
            uVar18 = (ulonglong)((byte)puVar20[0x18] + 4);
            if (DAT_14050be90 < 32.0522) {
              DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
            }
          }
          goto LAB_1402b8bbe;
        }
LAB_1402b8ba8:
        uVar18 = (ulonglong)((byte)puVar20[0x18] + 4);
        uVar16 = *(byte *)((longlong)puVar20 + 0x61) + 1;
      }
LAB_1402b8bc3:
      if ((puVar20[1] == 0x14) && (puVar20[0x2f] == 3)) {
        uVar16 = uVar16 * 2;
      }
      if ((*puVar20 == 0xc58) || (*puVar20 == 0xc80)) {
        uVar18 = (ulonglong)((int)uVar18 + 1);
      }
    }
    else {
      uVar18 = 0xc;
      DAT_14050be90 = DAT_14050be90 + 6.0;
      uVar16 = 7;
      uVar11 = FUN_1400a6ea0();
      local_150 = FUN_1402a5bcc(uVar11,2,0);
    }
    lVar10 = local_150;
    uVar7 = param_8;
    if ((param_8 == 0) && (uVar7 = 0xffffffff, puVar20[0x16] == 0x19)) {
      if (DAT_14050be90 < 174.128) {
        DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
      }
      local_1c0 = local_110;
      local_1c8 = local_140;
      FUN_1402c1094(0,0x3f800000,0x3f800000,&local_138);
      uVar7 = (((int)local_110[0] * 0x100 + (int)local_140[0]) * 0x100 + (int)(float)local_138) *
              0x100 + 0xff;
    }
    if ((param_10 != '\0') && ((param_5 & 8) != 0)) {
      iVar9 = FUN_14008c444(0,0xff);
      uVar7 = iVar9 - 0x100;
      iVar9 = FUN_14008c444(0xfffffffe);
      *param_4 = (float)iVar9 + *param_4;
      DAT_14050be90 = DAT_14050be90 + 195754.0;
      iVar9 = FUN_14008c444(0xfffffffe);
      param_4[1] = (float)iVar9 + param_4[1];
      DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
    }
    if ((param_8 == 0) && (puVar20[0x16] == 0x24)) {
      DAT_14050be8c = DAT_14050be8c + 1;
      lVar14 = FUN_1400a20d8();
      uVar7 = *(uint *)((longlong)(local_158 + 1) * 0x378 + *(longlong *)(lVar14 + 8) + 200);
    }
    if ((puVar20[1] == 4) && (local_118 != 0)) {
      DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
      uVar16 = FUN_14028693c(*(undefined1 *)(local_118 + 0x12));
      uVar18 = (ulonglong)uVar16;
      uVar16 = 1;
      DAT_14050be8c = DAT_14050be8c + 1;
    }
    if ((local_158 == 0x65a) && (param_8 == 0)) {
      uVar7 = FUN_140270fc4(*(undefined1 *)(local_118 + 0x12));
    }
    uVar4 = puVar20[0x16];
    iVar9 = (int)uVar18;
    if (((uVar4 < 0x28) && ((0xc008500000U >> ((longlong)(int)uVar4 & 0x3fU) & 1) != 0)) &&
       ((param_7 == '\0' || ((*(ushort *)((longlong)puVar20 + 0x72) >> 0xb & 1) == 0)))) {
      lVar14 = FUN_1400a20d8();
      local_138 = (longlong)(local_158 + 1) * 0x378 + *(longlong *)(lVar14 + 8);
      DAT_14050be8c = DAT_14050be8c + 0x3f;
      if (param_8 == 0) {
        uVar7 = *(uint *)(local_138 + 0xc4);
      }
      if (param_11 != '\0') {
        uVar7 = (uVar7 & 0xff000000) +
                ((uVar7 & 0xff0000) - (int)((float)(uVar7 & 0xff) * -0.7)) + (uVar7 & 0xff00);
      }
      fVar21 = param_6 * 0.5;
      local_178 = 0.0;
      local_174 = 0.0;
      local_184 = param_3[1] + param_4[1];
      local_188 = *param_3 + *param_4;
      local_168 = fVar21;
      local_164 = fVar21;
      uVar11 = FUN_1401b4b80();
      local_190 = 0;
      local_198 = 0;
      local_1a0 = &local_178;
      local_1a8 = (undefined *)CONCAT44(local_1a8._4_4_,uVar23);
      local_1b0 = CONCAT44(local_1b0._4_4_,uVar7);
      local_1b8 = 1;
      local_1c0 = &local_168;
      local_1c8 = &local_188;
      FUN_1402a70d8(uVar11,lVar10,uVar18,uVar16);
      if (param_8 == 0) {
        if (puVar20[0x16] == 0x26) {
          uVar7 = 0xffffffff;
        }
        else {
          uVar7 = *(uint *)(local_138 + 200);
        }
        if (param_11 != '\0') {
          uVar7 = (uVar7 & 0xff000000) +
                  ((uVar7 & 0xff0000) - (int)((float)(uVar7 & 0xff) * -0.7)) + (uVar7 & 0xff00);
        }
        local_188 = 0.0;
        local_184 = 0.0;
        local_174 = param_3[1] + param_4[1];
        local_178 = *param_3 + *param_4;
        local_168 = fVar21;
        local_164 = fVar21;
        uVar11 = FUN_1401b4b80();
        local_190 = 0;
        local_198 = 0;
        local_1a0 = &local_188;
        local_1a8 = (undefined *)CONCAT44(local_1a8._4_4_,uVar23);
        local_1b0 = CONCAT44(local_1b0._4_4_,uVar7);
        local_1b8 = 1;
        local_1c0 = &local_168;
        local_1c8 = &local_178;
        FUN_1402a70d8(uVar11,local_150,iVar9 + 1,uVar16);
      }
      uVar7 = param_8;
      if (param_8 == 0) {
        uVar7 = 0xffffffff;
      }
    }
    else if ((uVar4 == 6) && (puVar20[0x43] - 0x19 < 2)) {
      if (DAT_14050be90 < 169.604) {
        DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
      }
      local_184 = param_6 * 16.0 * 0.5 + param_3[1] + param_4[1];
      local_188 = *param_3 + *param_4;
      uVar11 = FUN_1401b4b80();
      FUN_1402a6e80(uVar11,&local_150,&local_188);
      DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
      local_188 = (float)local_150;
      local_184 = local_150._4_4_;
      lVar10 = FUN_1401b4b80();
      fVar21 = *(float *)(lVar10 + 0x20);
      lVar10 = FUN_1400f0780();
      local_1c8 = (float *)CONCAT44(local_1c8._4_4_,param_8);
      FUN_1400d7010(lVar10 + 0x10,*puVar20,fVar21 * param_6 * 0.5,&local_188);
    }
    else {
      if (((puVar20[0x1d] >> 9 & 1) == 0) ||
         ((param_7 != '\0' && ((*(ushort *)((longlong)puVar20 + 0x72) >> 0xb & 1) != 0)))) {
        if (param_11 != '\0') {
          uVar7 = (uVar7 & 0xff000000) +
                  ((uVar7 & 0xff0000) - (int)((float)(uVar7 & 0xff) * -0.7)) + (uVar7 & 0xff00);
        }
        if (uVar4 == 0x1a) {
          local_168 = param_6 * 0.5;
          local_188 = 0.0;
          local_184 = 0.0;
          local_174 = param_4[1] + param_3[1];
          local_178 = *param_3 + *param_4;
          local_164 = local_168;
          uVar11 = FUN_1401b4b80();
          lVar10 = local_150;
          local_190 = 0;
          local_198 = 0;
          local_1a0 = &local_188;
          local_1a8 = (undefined *)CONCAT44(local_1a8._4_4_,uVar23);
          local_1b0 = CONCAT44(local_1b0._4_4_,uVar7);
          local_1b8 = 1;
          local_1c0 = &local_168;
          local_1c8 = &local_178;
          FUN_1402a70d8(uVar11,local_150,uVar18,uVar16 + 1);
        }
        fVar21 = param_6 * 0.5;
        local_188 = 0.0;
        local_184 = 0.0;
        local_174 = param_3[1] + param_4[1];
        local_178 = *param_3 + *param_4;
        local_168 = fVar21;
        local_164 = fVar21;
        uVar11 = FUN_1401b4b80();
        local_190 = 0;
        local_198 = 0;
        local_1a0 = &local_188;
        local_1a8 = (undefined *)CONCAT44(local_1a8._4_4_,uVar23);
        local_1b0 = CONCAT44(local_1b0._4_4_,uVar7);
        local_1b8 = 1;
        local_1c0 = &local_168;
        local_1c8 = &local_178;
        FUN_1402a70d8(uVar11,lVar10,uVar18,uVar16);
        if (local_158 != 0x7fc) goto LAB_1402b9f12;
        local_188 = 0.0;
        local_184 = 0.0;
        local_174 = param_3[1] + param_4[1];
        local_178 = *param_3 + *param_4;
        local_168 = fVar21;
        local_164 = fVar21;
        uVar11 = FUN_1401b4b80();
        uVar19 = (ulonglong)uVar16;
        uVar18 = (ulonglong)(iVar9 + 1);
LAB_1402b9ec6:
        lVar10 = local_150;
      }
      else {
        fVar21 = param_6 * 0.5;
        uVar4 = *puVar20;
        local_1a8._0_4_ = uVar23;
        local_1b0._0_4_ = uVar7;
        if (uVar4 == 0x16b6) {
          if (DAT_14050be90 < 60.2378) {
            DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
          }
          local_188 = 0.0;
          local_184 = 0.0;
          local_174 = param_3[1] + param_4[1];
          local_178 = *param_3 + *param_4;
          local_168 = fVar21;
          local_164 = fVar21;
          uVar11 = FUN_1401b4b80();
          local_190 = 0;
          local_198 = 0;
          local_1a0 = &local_188;
          local_1b8 = 1;
          local_1c0 = &local_168;
          local_1c8 = &local_178;
          FUN_1402a70d8(uVar11,lVar10,uVar18,uVar16);
          DAT_14050be90 = DAT_14050be90 + 195145.0;
          DAT_14050be8c = DAT_14050be8c + 1;
          local_188 = 0.0;
          local_184 = 0.0;
          local_174 = param_3[1] + param_4[1];
          local_178 = *param_3 + *param_4;
          local_168 = fVar21;
          local_164 = fVar21;
          uVar11 = FUN_1401b4b80();
          local_190 = 0;
          local_198 = 0;
          local_1a0 = &local_188;
          local_1a8 = (undefined *)CONCAT44(local_1a8._4_4_,uVar23);
          local_1b0 = CONCAT44(local_1b0._4_4_,uVar7);
          local_1b8 = 1;
          local_1c0 = &local_168;
          local_1c8 = &local_178;
          FUN_1402a70d8(uVar11,lVar10,4);
          DAT_14050be8c = DAT_14050be8c + 0x4b;
          local_188 = 0.0;
          local_184 = 0.0;
          local_174 = param_3[1] + param_4[1];
          local_178 = *param_3 + *param_4;
          local_168 = fVar21;
          local_164 = fVar21;
          uVar11 = FUN_1401b4b80();
          uVar19 = 0;
          uVar18 = 7;
        }
        else {
          if ((puVar20[0x1d] >> 10 & 1) != 0) {
            uVar11 = FUN_1400a20d8();
            FUN_140278860(uVar11,uVar4 + 1);
            iVar9 = FUN_1402d3d58();
            if (iVar9 % 100 == 1) {
              DAT_14050be90 = DAT_14050be90 + (float)(int)DAT_14050be88;
            }
            uVar16 = *puVar20;
            if ((uVar16 - 0x16ca < 99) && ((uVar16 & 1) == 0)) {
              DAT_14050be8c = DAT_14050be8c + 0x20;
              DAT_14050be90 = DAT_14050be90 + 181863.0;
              local_188 = 0.0;
              local_184 = 0.0;
              local_174 = param_3[1] + param_4[1];
              local_178 = *param_3 + *param_4;
              local_168 = fVar21;
              local_164 = fVar21;
              uVar11 = FUN_1401b4b80();
              lVar10 = local_150;
              local_190 = 0;
              local_198 = 0;
              local_1a0 = &local_188;
              local_1b8 = 1;
              local_1c0 = &local_168;
              local_1c8 = &local_178;
              FUN_1402a70d8(uVar11,local_150,8,0xc);
              local_188 = 0.0;
              local_184 = 0.0;
              local_174 = param_3[1] + param_4[1];
              local_178 = *param_3 + *param_4;
              local_168 = fVar21;
              local_164 = fVar21;
              uVar11 = FUN_1401b4b80();
              local_190 = 0;
              local_198 = 0;
              local_1a0 = &local_188;
              local_1b8 = 1;
              local_1c0 = &local_168;
              local_1c8 = &local_178;
              local_1a8._0_4_ = uVar23;
              local_1b0._0_4_ = uVar7;
              FUN_1402a70d8(uVar11,lVar10,0xf);
              DAT_14050be90 = DAT_14050be90 + 137913.0;
              FUN_1402367a4(puVar20,local_140,&local_138);
              iVar9 = *(int *)(lVar10 + 0x80);
              iVar17 = (int)(float)local_138 * iVar9 + (int)local_140[0];
              local_188 = 0.0;
              local_184 = 0.0;
              local_174 = param_3[1] + param_4[1];
              local_178 = *param_3 + *param_4;
              local_168 = fVar21;
              local_164 = fVar21;
              uVar11 = FUN_1401b4b80();
              local_190 = 0;
              local_198 = 0;
              local_1a0 = &local_188;
              local_1b8 = 1;
              local_1c0 = &local_168;
              local_1c8 = &local_178;
              local_1a8._0_4_ = uVar23;
              local_1b0._0_4_ = uVar7;
              FUN_1402a70d8(uVar11,local_150,(longlong)iVar17 % (longlong)iVar9 & 0xffffffff,
                            (longlong)iVar17 / (longlong)iVar9 & 0xffffffff);
              local_188 = 0.0;
              local_184 = 0.0;
              local_174 = param_3[1] + param_4[1];
              local_178 = *param_3 + *param_4;
              local_168 = fVar21;
              local_164 = fVar21;
              uVar11 = FUN_1401b4b80();
              lVar10 = local_150;
              local_190 = 0;
              local_198 = 0;
              local_1a0 = &local_188;
              local_1a8 = (undefined *)CONCAT44(local_1a8._4_4_,uVar23);
              local_1b0 = CONCAT44(local_1b0._4_4_,uVar7);
              local_1b8 = 1;
              local_1c0 = &local_168;
              local_1c8 = &local_178;
              FUN_1402a70d8(uVar11,local_150);
              local_e8 = 0xf;
              local_f0 = 0;
              local_100 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
              FUN_140004d38(&local_100,puVar20 + 4,0,0xffffffffffffffff);
              local_c8 = 0xf;
              local_d0 = 0;
              local_e0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
              DAT_14050be90 = DAT_14050be90 + 162239.0;
              pbVar15 = &local_100;
              if (0xf < local_e8) {
                pbVar15 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                          CONCAT71(uStack_ff,local_100);
              }
              local_1c8 = (float *)((ulonglong)local_1c8 & 0xffffffffffffff00);
              cVar5 = FUN_140285424(pbVar15,"(Filigree)",&local_e0,1);
              if (cVar5 == '\0') {
                pbVar15 = &local_100;
                if (0xf < local_e8) {
                  pbVar15 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                            CONCAT71(uStack_ff,local_100);
                }
                local_1c8 = (float *)((ulonglong)local_1c8 & 0xffffffffffffff00);
                cVar5 = FUN_140285424(pbVar15,"(Harlequin)",&local_e0,1);
                if (cVar5 == '\0') {
                  pbVar15 = &local_100;
                  if (0xf < local_e8) {
                    pbVar15 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                              CONCAT71(uStack_ff,local_100);
                  }
                  local_1c8 = (float *)((ulonglong)local_1c8 & 0xffffffffffffff00);
                  cVar5 = FUN_140285424(pbVar15,"(Plaid)",&local_e0,1);
                  if (cVar5 == '\0') {
                    pbVar15 = &local_100;
                    if (0xf < local_e8) {
                      pbVar15 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                CONCAT71(uStack_ff,local_100);
                    }
                    local_1c8 = (float *)((ulonglong)local_1c8 & 0xffffffffffffff00);
                    cVar5 = FUN_140285424(pbVar15,"(Cross)",&local_e0,1);
                    if (cVar5 == '\0') {
                      pbVar15 = &local_100;
                      if (0xf < local_e8) {
                        pbVar15 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *
                                  )CONCAT71(uStack_ff,local_100);
                      }
                      local_1c8 = (float *)((ulonglong)local_1c8 & 0xffffffffffffff00);
                      cVar5 = FUN_140285424(pbVar15,"(Slant)",&local_e0,1);
                      if (cVar5 == '\0') {
                        pbVar15 = &local_100;
                        if (0xf < local_e8) {
                          pbVar15 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                     *)CONCAT71(uStack_ff,local_100);
                        }
                        local_1c8 = (float *)((ulonglong)local_1c8 & 0xffffffffffffff00);
                        cVar5 = FUN_140285424(pbVar15,"(Panel)",&local_e0,1);
                        if (cVar5 == '\0') {
                          pbVar15 = &local_100;
                          if (0xf < local_e8) {
                            pbVar15 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                       *)CONCAT71(uStack_ff,local_100);
                          }
                          local_1c8 = (float *)((ulonglong)local_1c8 & 0xffffffffffffff00);
                          cVar5 = FUN_140285424(pbVar15,"(Stripe)",&local_e0,1);
                          if (cVar5 == '\0') {
                            pbVar15 = &local_100;
                            if (0xf < local_e8) {
                              pbVar15 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                         *)CONCAT71(uStack_ff,local_100);
                            }
                            local_1c8 = (float *)((ulonglong)local_1c8 & 0xffffffffffffff00);
                            cVar5 = FUN_140285424(pbVar15,"(Flame)",&local_e0,1);
                            if (cVar5 == '\0') {
                              pbVar15 = &local_100;
                              if (0xf < local_e8) {
                                pbVar15 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                           *)CONCAT71(uStack_ff,local_100);
                              }
                              local_1c8 = (float *)((ulonglong)local_1c8 & 0xffffffffffffff00);
                              cVar5 = FUN_140285424(pbVar15,"(Division)",&local_e0,1);
                              if (cVar5 == '\0') {
                                iVar17 = iVar17 + 2;
                              }
                              else {
                                iVar17 = iVar17 + 0x14;
                              }
                            }
                            else {
                              iVar17 = iVar17 + 0x12;
                            }
                          }
                          else {
                            DAT_14050be8c =
                                 DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
                            iVar17 = iVar17 + 0x10;
                          }
                        }
                        else {
                          iVar17 = iVar17 + 0xe;
                        }
                      }
                      else {
                        DAT_14050be8c = DAT_14050be8c + 0x2e;
                        iVar17 = iVar17 + 0xc;
                      }
                    }
                    else {
                      DAT_14050be8c = DAT_14050be8c + 1;
                      iVar17 = iVar17 + 10;
                    }
                  }
                  else {
                    iVar17 = iVar17 + 8;
                  }
                }
                else {
                  if (DAT_14050be90 < 80.9474) {
                    DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
                  }
                  iVar17 = iVar17 + 6;
                }
              }
              else {
                iVar17 = iVar17 + 4;
              }
              local_188 = 0.0;
              local_184 = 0.0;
              local_174 = param_3[1] + param_4[1];
              local_178 = *param_3 + *param_4;
              iVar9 = *(int *)(lVar10 + 0x80);
              local_168 = fVar21;
              local_164 = fVar21;
              uVar11 = FUN_1401b4b80();
              lVar10 = local_150;
              local_190 = 0;
              local_198 = 0;
              local_1a0 = &local_188;
              local_1b8 = 1;
              local_1c0 = &local_168;
              local_1c8 = &local_178;
              local_1a8._0_4_ = uVar23;
              local_1b0._0_4_ = uVar7;
              FUN_1402a70d8(uVar11,local_150,(longlong)iVar17 % (longlong)iVar9 & 0xffffffff,
                            (longlong)iVar17 / (longlong)iVar9 & 0xffffffff);
              local_188 = 0.0;
              local_184 = 0.0;
              local_174 = param_3[1] + param_4[1];
              local_178 = *param_3 + *param_4;
              iVar9 = *(int *)(lVar10 + 0x80);
              local_168 = fVar21;
              local_164 = fVar21;
              uVar11 = FUN_1401b4b80();
              local_190 = 0;
              local_198 = 0;
              local_1a0 = &local_188;
              local_1a8 = (undefined *)CONCAT44(local_1a8._4_4_,uVar23);
              local_1b0 = CONCAT44(local_1b0._4_4_,uVar7);
              local_1b8 = 1;
              local_1c0 = &local_168;
              local_1c8 = &local_178;
              FUN_1402a70d8(uVar11,local_150,(longlong)(iVar17 + 1) % (longlong)iVar9 & 0xffffffff,
                            (longlong)(iVar17 + 1) / (longlong)iVar9 & 0xffffffff);
              DAT_14050be8c = DAT_14050be8c + 1;
              if (0xf < local_c8) {
                FUN_140004184(CONCAT71(uStack_df,local_e0),local_c8 + 1,1);
              }
              local_c8 = 0xf;
              local_d0 = 0;
              local_e0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
              if (0xf < local_e8) {
                FUN_140004184(CONCAT71(uStack_ff,local_100),local_e8 + 1,1);
              }
            }
            else if (uVar16 - 0x16be < 7) {
              DAT_14050be8c = DAT_14050be8c + 10;
              FUN_1402367a4(puVar20,&local_138,local_140);
              local_138 = CONCAT44(local_138._4_4_,0xc);
              DAT_14050be8c = DAT_14050be8c + 1;
              iVar9 = *(int *)(local_150 + 0x80);
              iVar17 = iVar9 * (int)local_140[0];
              local_188 = 0.0;
              local_184 = 0.0;
              local_174 = param_3[1] + param_4[1];
              local_178 = *param_3 + *param_4;
              local_168 = fVar21;
              local_164 = fVar21;
              uVar11 = FUN_1401b4b80();
              lVar10 = local_150;
              local_190 = 0;
              local_198 = 0;
              local_1a0 = &local_188;
              local_1b8 = 1;
              local_1c0 = &local_168;
              local_1c8 = &local_178;
              FUN_1402a70d8(uVar11,local_150,(longlong)(iVar17 + 0xc) % (longlong)iVar9 & 0xffffffff
                            ,(longlong)(iVar17 + 0xc) / (longlong)iVar9 & 0xffffffff);
              DAT_14050be90 = DAT_14050be90 + -17691.6;
              local_188 = 0.0;
              local_184 = 0.0;
              local_174 = param_3[1] + param_4[1];
              local_178 = *param_3 + *param_4;
              iVar9 = *(int *)(lVar10 + 0x80);
              local_168 = fVar21;
              local_164 = fVar21;
              uVar11 = FUN_1401b4b80();
              lVar10 = local_150;
              local_190 = 0;
              local_198 = 0;
              local_1a0 = &local_188;
              local_1b8 = 1;
              local_1c0 = &local_168;
              local_1c8 = &local_178;
              local_1a8._0_4_ = uVar23;
              local_1b0._0_4_ = uVar7;
              FUN_1402a70d8(uVar11,local_150,(longlong)(iVar17 + 0xd) % (longlong)iVar9 & 0xffffffff
                            ,(longlong)(iVar17 + 0xd) / (longlong)iVar9 & 0xffffffff);
              local_188 = 0.0;
              local_184 = 0.0;
              local_174 = param_3[1] + param_4[1];
              local_178 = *param_3 + *param_4;
              iVar9 = *(int *)(lVar10 + 0x80);
              local_168 = fVar21;
              local_164 = fVar21;
              uVar11 = FUN_1401b4b80();
              lVar10 = local_150;
              local_190 = 0;
              local_198 = 0;
              local_1a0 = &local_188;
              local_1a8 = (undefined *)CONCAT44(local_1a8._4_4_,uVar23);
              local_1b0 = CONCAT44(local_1b0._4_4_,uVar7);
              local_1b8 = 1;
              local_1c0 = &local_168;
              local_1c8 = &local_178;
              FUN_1402a70d8(uVar11,local_150,(longlong)(iVar17 + 0xe) % (longlong)iVar9 & 0xffffffff
                            ,(longlong)(iVar17 + 0xe) / (longlong)iVar9 & 0xffffffff);
              local_188 = 0.0;
              local_184 = 0.0;
              local_174 = param_3[1] + param_4[1];
              local_178 = *param_3 + *param_4;
              iVar9 = *(int *)(lVar10 + 0x80);
              local_168 = fVar21;
              local_164 = fVar21;
              uVar11 = FUN_1401b4b80();
              uVar19 = (longlong)(iVar17 + 0xf) / (longlong)iVar9 & 0xffffffff;
              uVar18 = (longlong)(iVar17 + 0xf) % (longlong)iVar9 & 0xffffffff;
              goto LAB_1402b9ec6;
            }
            goto LAB_1402b9f12;
          }
          local_188 = 0.0;
          local_184 = 0.0;
          local_174 = param_4[1] + param_3[1];
          local_178 = *param_3 + *param_4;
          if ((uVar4 - 0x16c6 & 0xfffffffd) == 0) {
            local_168 = fVar21;
            local_164 = fVar21;
            uVar11 = FUN_1401b4b80();
            uVar19 = (ulonglong)uVar16;
            uVar18 = (ulonglong)(iVar9 + 4);
          }
          else {
            local_168 = fVar21;
            local_164 = fVar21;
            uVar11 = FUN_1401b4b80();
            uVar19 = (ulonglong)uVar16;
          }
        }
      }
      local_190 = 0;
      local_198 = 0;
      local_1a0 = &local_188;
      local_1a8 = (undefined *)CONCAT44(local_1a8._4_4_,uVar23);
      local_1b0 = CONCAT44(local_1b0._4_4_,uVar7);
      local_1b8 = 1;
      local_1c0 = &local_168;
      local_1c8 = &local_178;
      FUN_1402a70d8(uVar11,lVar10,uVar18,uVar19);
    }
LAB_1402b9f12:
    if ((param_8 == 0) && ((puVar20[0x16] == 0x19 || (puVar20[0x16] == 0x24)))) {
      uVar7 = 0xffffffff;
    }
    if ((param_7 != '\0') || (cVar5 = FUN_14027d640(local_158), cVar5 != '\0')) goto LAB_1402b9fff;
    if (param_11 != '\0') {
      return;
    }
    uVar23 = FUN_140236750(puVar20);
    if (param_12 != '\0') {
      local_188 = 0.0;
      local_184 = 0.0;
      local_168 = param_6;
      local_164 = param_6;
      local_174 = param_4[1] + param_3[1];
      local_178 = *param_3 + *param_4;
      uVar11 = FUN_1401b4b80();
      local_190 = 0;
      local_198 = 0;
      local_1a0 = &local_188;
      local_1a8 = (undefined *)((ulonglong)local_1a8 & 0xffffffff00000000);
      local_1b0 = CONCAT44(local_1b0._4_4_,uVar7);
      local_1b8 = 1;
      local_1c0 = &local_168;
      local_1c8 = &local_178;
      FUN_1402a70d8(uVar11,*(undefined8 *)((longlong)local_128 + 0xf0),uVar23,0);
      goto LAB_1402b9fff;
    }
  }
  lVar10 = local_118;
  if (param_10 != '\0') {
    return;
  }
  if (local_118 == 0) {
    return;
  }
  if (puVar20[1] == 4) {
    return;
  }
  if (*(short *)(local_118 + 0x10) == 0x65a) {
    return;
  }
  if (*(short *)(local_118 + 0x10) == 0x176c) {
    return;
  }
  DAT_14050be90 = DAT_14050be90 + -17579.2;
  if (*(byte *)(local_118 + 0x12) < 2) {
    return;
  }
  if (DAT_14050be90 < 137.531) {
    DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
  }
  local_184 = param_4[1] + param_3[1];
  local_188 = *param_3 + *param_4 + 7.0;
  if (puVar20[1] == 0x40) {
    local_188 = local_188 + 3.0;
  }
  uVar11 = FUN_1401b4b80();
  pfVar13 = (float *)FUN_1402a6e80(uVar11,&local_128,&local_188);
  fVar21 = *pfVar13;
  fVar1 = pfVar13[1];
  local_c8 = 0xf;
  local_d0 = 0;
  local_e0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  lVar14 = FUN_1401b4b80();
  fVar22 = *(float *)(lVar14 + 0x20) * 0.3;
  if (puVar20[1] == 0x40) {
    bVar3 = *(byte *)(lVar10 + 0x12);
    iVar9 = FUN_14015e664(*puVar20);
    if ((int)(uint)bVar3 < iVar9) {
      uVar11 = FUN_140031558(local_a0,bVar3);
      uVar11 = FUN_1400313b0(local_c0,uVar11,&DAT_14036c8d4);
      FID_conflict_operator_(&local_e0,uVar11);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_c0);
      pbVar15 = local_a0;
      goto LAB_1402ba1d0;
    }
    uVar11 = FUN_140031558(local_c0,bVar3);
    uVar11 = FUN_1400118c4(local_a0,&DAT_14036c8b4,uVar11);
    uVar11 = FUN_1400313b0(&local_100,uVar11,&DAT_14036cc94);
    FID_conflict_operator_(&local_e0,uVar11);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_100);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_a0);
  }
  else {
    uVar11 = FUN_140031558(local_c0,*(undefined1 *)(lVar10 + 0x12));
    FID_conflict_operator_(&local_e0,uVar11);
  }
  pbVar15 = local_c0;
LAB_1402ba1d0:
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(pbVar15);
  lVar10 = FUN_1400a6e18();
  local_1a8 = &DAT_140409480;
  local_1b0 = 0;
  local_1b8 = 0x96;
  local_1c8._0_4_ = 3;
  local_1c0._0_4_ = fVar22;
  FUN_14005ee20(lVar10 + 0x3a0,fVar21 + 1.0,fVar1 + 1.0,&local_e0);
  lVar10 = FUN_1400a6e18();
  local_1a8 = &DAT_140409480;
  local_1b0 = 0;
  local_1b8 = 0xffffffff;
  local_1c0 = (float *)CONCAT44(local_1c0._4_4_,fVar22);
  local_1c8 = (float *)CONCAT44(local_1c8._4_4_,3);
  FUN_14005ed4c(lVar10 + 0x3a0,fVar21,fVar1,&local_e0);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_e0);
  return;
}
