
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140234078(undefined8 param_1)

{
  float fVar1;
  float fVar2;
  undefined4 uVar3;
  ulonglong uVar4;
  double dVar5;
  char cVar6;
  int iVar7;
  uint uVar8;
  ulong uVar9;
  undefined8 uVar10;
  float *pfVar11;
  undefined8 uVar12;
  longlong lVar13;
  undefined8 *puVar14;
  char *pcVar15;
  longlong *plVar16;
  ulonglong uVar17;
  char *_Str;
  undefined8 *puVar18;
  size_t _Size;
  int iVar19;
  int iVar20;
  float fVar21;
  float fVar22;
  undefined1 auStack_1f8 [32];
  float *local_1d8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_1d0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_1c8;
  float local_1c0;
  ulong local_1b8;
  float local_1a8 [2];
  float local_1a0 [2];
  undefined8 *local_198;
  undefined8 *local_190;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_180;
  float local_178;
  float local_174;
  float local_170;
  undefined4 local_16c;
  float local_160;
  float local_15c;
  float local_158;
  undefined4 local_154;
  longlong local_148;
  longlong local_140;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_128 [16];
  undefined8 local_118;
  undefined8 local_110;
  undefined8 local_108;
  undefined1 local_f8;
  undefined7 uStack_f7;
  undefined8 local_e8;
  ulonglong local_e0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_d8;
  undefined7 uStack_d7;
  undefined8 local_c8;
  ulonglong local_c0;
  undefined1 local_b8;
  undefined7 uStack_b7;
  undefined8 local_a8;
  ulonglong local_a0;
  ulonglong local_98;

  local_108 = 0xfffffffffffffffe;
  local_98 = DAT_1403fff60 ^ (ulonglong)auStack_1f8;
  if (DAT_14040b6a8 < 90.2758) {
    DAT_14040b6a4 = DAT_14040b6a4 - DAT_14040b6a0;
  }
  local_a0 = 0xf;
  iVar20 = 0;
  local_a8 = 0;
  local_b8 = 0;
  FUN_140004e60(&local_b8,"WorldSelectMenu",0xf);
  uVar10 = FUN_140008a50();
  uVar10 = FUN_14001dc6c(uVar10,&local_b8);
  iVar19 = 1;
  if (0xf < local_a0) {
    FUN_140004184(CONCAT71(uStack_b7,local_b8),local_a0 + 1,1);
  }
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8 = 0;
  FUN_140233f68(uVar10);
  FUN_140094c5c(&local_148,param_1);
  DAT_14040b6a4 = DAT_14040b6a4 + 1;
  pfVar11 = (float *)FUN_1400900d4(local_1a8);
  fVar1 = *pfVar11;
  pfVar11 = (float *)FUN_140091160(local_1a0,0x41c80000,0);
  fVar2 = *pfVar11;
  local_e0 = 0xf;
  local_e8 = 0;
  local_f8 = 0;
  FUN_140004e60(&local_f8,"name_input_box",0xe);
  uVar12 = FUN_14001dc6c(uVar10,&local_f8);
  lVar13 = FUN_14002f318(local_1a8,uVar12);
  fVar21 = *(float *)(lVar13 + 4);
  if (0xf < local_e0) {
    FUN_140004184(CONCAT71(uStack_f7,local_f8),local_e0 + 1,1);
  }
  local_e0 = 0xf;
  local_e8 = 0;
  local_f8 = 0;
  FUN_140004e60(&local_f8,"name_input_box",0xe);
  uVar12 = FUN_14001dc6c(uVar10,&local_f8);
  lVar13 = FUN_14002f180(local_1a8,uVar12);
  fVar21 = fVar21 + *(float *)(lVar13 + 4) * 1.7;
  if (0xf < local_e0) {
    FUN_140004184(CONCAT71(uStack_f7,local_f8),local_e0 + 1,1);
  }
  local_e0 = 0xf;
  local_e8 = 0;
  local_f8 = 0;
  FUN_140004e60(&local_f8,&DAT_14035eba8,4);
  uVar12 = FUN_14001dc6c(uVar10,&local_f8);
  lVar13 = FUN_14002f318(local_1a8,uVar12);
  uVar3 = *(undefined4 *)(lVar13 + 4);
  if (0xf < local_e0) {
    FUN_140004184(CONCAT71(uStack_f7,local_f8),local_e0 + 1,1);
  }
  fVar22 = 1.0;
  DAT_14040b6a4 = DAT_14040b6a4 + 0x32;
  local_1a8[0] = fVar2;
  local_1a0[0] = fVar21;
  iVar7 = FUN_14008fc58();
  if (0x59f < iVar7) {
    fVar22 = 1.8;
  }
  if (0 < (int)(local_140 - local_148 >> 5)) {
    do {
      uVar17 = 0xf;
      local_e8 = 0;
      local_f8 = 0;
      local_e0 = uVar17;
      FUN_140004e60(&local_f8,&DAT_14035eaf4,1);
      FUN_140096078(&local_148,&local_198,iVar20,&local_f8);
      if (0xf < local_e0) {
        FUN_140004184(CONCAT71(uStack_f7,local_f8),local_e0 + 1,1);
      }
      puVar18 = local_198;
      local_e8 = 0;
      local_f8 = 0;
      DAT_14040b6a8 = DAT_14040b6a8 + 241212.0;
      local_e0 = uVar17;
      if (local_198 != local_190) {
        puVar14 = local_198;
        if (0xf < (ulonglong)local_198[3]) {
          puVar14 = (undefined8 *)*local_198;
        }
        uVar4 = local_198[2];
        _Size = 7;
        if (uVar4 < 7) {
          _Size = uVar4;
        }
        if ((_Size == 0) || (iVar7 = memcmp(puVar14,"default",_Size), iVar7 == 0)) {
          if (uVar4 < 7) {
            uVar8 = 0xffffffff;
          }
          else {
            uVar8 = (uint)(7 < uVar4);
          }
          if (uVar8 == 0) {
            local_c0 = 0xf;
            local_c8 = 0;
            local_d8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
            FUN_140004e60(&local_d8,"lastworld",9);
            puVar18 = local_198;
            uVar12 = FUN_1400a6e18();
            uVar12 = FUN_1400a4594(uVar12,&local_d8);
            FUN_1400985f0(uVar12,puVar18 + 4);
            if (0xf < local_c0) {
              FUN_140004184(CONCAT71(uStack_d7,local_d8),local_c0 + 1,1);
            }
            goto LAB_14023465b;
          }
        }
        puVar14 = puVar18;
        if (0xf < (ulonglong)puVar18[3]) {
          puVar14 = (undefined8 *)*puVar18;
        }
        iVar7 = FUN_1401e1d70(puVar14,uVar4,"add_floater",0xb);
        if (iVar7 == 0) {
          local_c0 = 0xf;
          local_c8 = 0;
          local_d8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
          FUN_140004d38(&local_d8,puVar18 + 4,0,0xffffffffffffffff);
          pcVar15 = (char *)(local_198 + 0x10);
          if (0xf < (ulonglong)local_198[0x13]) {
            pcVar15 = *(char **)pcVar15;
          }
          plVar16 = local_198 + 0xc;
          if (0xf < (ulonglong)local_198[0xf]) {
            plVar16 = (longlong *)*plVar16;
          }
          _Str = (char *)(local_198 + 8);
          if (0xf < (ulonglong)local_198[0xb]) {
            _Str = *(char **)_Str;
          }
          local_178 = fVar2;
          local_174 = fVar21;
          local_170 = fVar1 + fVar2;
          local_16c = uVar3;
          uVar9 = strtoul(pcVar15,(char **)0x0,0);
          dVar5 = (double)FUN_1402d8830(plVar16);
          iVar7 = FID_conflict_atoi(_Str);
          local_1c8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                      CONCAT44(local_1c8._4_4_,iVar7);
          local_1d0 = &local_d8;
          local_1d8 = &local_178;
          local_1c0 = (float)dVar5 * fVar22;
          local_1b8 = uVar9;
          FUN_14023325c(iVar19,uVar10,local_1a8,local_1a0);
        }
        else {
          cVar6 = FUN_1401b4fbc(puVar18,"add_button");
          if (cVar6 == '\0') goto LAB_14023465b;
          local_180 = &local_d8;
          local_c0 = 0xf;
          local_c8 = 0;
          local_d8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
          FUN_140004d38(&local_d8,puVar18 + 8,0,0xffffffffffffffff);
          puVar18 = local_198;
          local_118 = 0;
          local_110 = 0;
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                    (local_128,false,0);
          FUN_140004d38(local_128,puVar18 + 4,0,0xffffffffffffffff);
          pcVar15 = (char *)(local_198 + 0x10);
          if (0xf < (ulonglong)local_198[0x13]) {
            pcVar15 = *(char **)pcVar15;
          }
          puVar18 = local_198 + 0xc;
          if (0xf < (ulonglong)local_198[0xf]) {
            puVar18 = (undefined8 *)*puVar18;
          }
          local_160 = fVar2;
          local_15c = fVar21;
          local_158 = fVar1 + fVar2;
          local_154 = uVar3;
          uVar9 = strtoul(pcVar15,(char **)0x0,0);
          dVar5 = (double)FUN_1402d8830(puVar18);
          local_1c0 = (float)dVar5 * fVar22;
          local_1c8 = &local_d8;
          local_1d0 = local_128;
          local_1d8 = &local_160;
          local_1b8 = uVar9;
          FUN_140233920(iVar19,uVar10,local_1a8,local_1a0);
        }
        iVar19 = iVar19 + 1;
      }
LAB_14023465b:
      FUN_14000bc94(&local_198);
      iVar20 = iVar20 + 1;
    } while (iVar20 < (int)(local_140 - local_148 >> 5));
  }
  FUN_140094d14(&local_148);
  return;
}
