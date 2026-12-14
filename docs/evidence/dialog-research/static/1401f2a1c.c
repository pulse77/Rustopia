/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1401f2a1c(longlong param_1,float *param_2,undefined8 param_3,
                  basic_string<char,std::char_traits<char>,std::allocator<char>_> *param_4,
                  basic_string<char,std::char_traits<char>,std::allocator<char>_> *param_5,
                  basic_string<char,std::char_traits<char>,std::allocator<char>_> *param_6)

{
  int iVar1;
  char cVar2;
  undefined8 uVar3;
  longlong lVar4;
  float *pfVar5;
  longlong lVar6;
  int *piVar7;
  float fVar8;
  uint uVar9;
  float fVar10;
  undefined1 auStack_1b8 [32];
  undefined1 *local_198;
  uint local_190;
  undefined4 local_188;
  code *local_178;
  undefined1 *local_170;
  undefined1 local_168 [16];
  undefined8 local_158;
  undefined8 local_150;
  undefined1 local_148 [16];
  undefined8 local_138;
  undefined8 local_130;
  undefined8 local_128;
  undefined1 local_120 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_100;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_f8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_f0;
  undefined1 local_e8;
  undefined7 uStack_e7;
  undefined8 local_d8;
  ulonglong local_d0;
  undefined4 local_c8 [4];
  undefined4 local_b8;
  undefined1 local_a8;
  undefined8 local_98;
  undefined8 local_90;
  undefined8 local_88;
  ulonglong local_78;
  
  local_128 = 0xfffffffffffffffe;
  local_78 = DAT_1403fff60 ^ (ulonglong)auStack_1b8;
  local_f8 = param_5;
  local_f0 = param_6;
  param_2[1] = param_2[1] + 5.0;
  DAT_14040b498 = DAT_14040b498 + 18127.7;
  local_100 = param_4;
  fVar8 = (float)FUN_1400910b0(0x41200000);
  fVar8 = fVar8 + param_2[1];
  param_2[1] = fVar8;
  if (DAT_14040b498 < 114.811) {
    DAT_14040b494 = DAT_14040b494 - DAT_14040b490;
  }
  fVar10 = *param_2 + 20.0;
  local_d0 = 0xf;
  local_d8 = 0;
  local_e8 = 0;
  FUN_140004e60(&local_e8,"returnName",10);
  uVar3 = FUN_14006a64c(param_1 + 0x88,&local_e8);
  FUN_1400985f0(uVar3,param_4);
  if (0xf < local_d0) {
    FUN_140004184(CONCAT71(uStack_e7,local_e8),local_d0 + 1,1);
  }
  uVar9 = FUN_14002f8d4(1,0x3f800000,0x4179999a);
  if (*(longlong *)(param_5 + 0x10) != 0) {
    local_178 = (code *)local_168;
    local_150 = 0xf;
    local_158 = 0;
    local_168[0] = 0;
    FUN_140004d38(local_168,param_5,0,0xffffffffffffffff);
    local_130 = 0xf;
    local_138 = 0;
    local_148[0] = 0;
    FUN_140004e60(local_148,"button_cancel",0xd);
    local_190 = local_190 & 0xffffff00;
    local_198 = local_168;
    lVar4 = FUN_140021288(param_1,local_148,fVar10,fVar8);
    FUN_14002a7c4(lVar4,1,uVar9);
    local_178 = FUN_1401e8c00;
    FUN_14003132c(local_c8,&local_178);
    local_d0 = 0xf;
    local_d8 = 0;
    local_e8 = 0;
    FUN_140004e60(&local_e8,"OnButtonSelected",0x10);
    uVar3 = FUN_14006a564(lVar4 + 0x88,&local_e8);
    FUN_14003175c(uVar3,local_120,local_c8,0);
    FUN_140082dac(local_120);
    if (0xf < local_d0) {
      FUN_140004184(CONCAT71(uStack_e7,local_e8),local_d0 + 1,1);
    }
    local_d0 = 0xf;
    local_d8 = 0;
    local_e8 = 0;
    FUN_140012d98(local_c8);
    pfVar5 = (float *)FUN_14002f180(&local_170,lVar4);
    fVar10 = fVar10 + *pfVar5 + 60.0;
    local_188 = 1;
    local_198 = (undefined1 *)CONCAT71(local_198._1_7_,1);
    local_190 = uVar9;
    FUN_14021eea0(lVar4,0x4ccfdff,0x4ccfdff,0x41200000);
    FUN_1400300c8(lVar4,0x96);
    if (DAT_14040b498 < 113.342) {
      DAT_14040b494 = DAT_14040b494 - DAT_14040b490;
    }
  }
  if (*(longlong *)(param_6 + 0x10) != 0) {
    local_170 = local_148;
    local_130 = 0xf;
    local_138 = 0;
    local_148[0] = 0;
    FUN_140004d38(local_148,param_6,0,0xffffffffffffffff);
    local_150 = 0xf;
    local_158 = 0;
    local_168[0] = 0;
    FUN_140004e60(local_168,"button_ok",9);
    local_190 = local_190 & 0xffffff00;
    local_198 = local_148;
    lVar4 = FUN_140021288(param_1,local_168,fVar10,fVar8);
    FUN_14002a7c4(lVar4,1,uVar9);
    local_178 = FUN_1401e8c00;
    FUN_14003132c(local_c8,&local_178);
    local_d0 = 0xf;
    local_d8 = 0;
    local_e8 = 0;
    FUN_140004e60(&local_e8,"OnButtonSelected",0x10);
    uVar3 = FUN_14006a564(lVar4 + 0x88,&local_e8);
    FUN_14003175c(uVar3,local_120,local_c8,0);
    FUN_140082dac(local_120);
    if (0xf < local_d0) {
      FUN_140004184(CONCAT71(uStack_e7,local_e8),local_d0 + 1,1);
    }
    local_d0 = 0xf;
    local_d8 = 0;
    local_e8 = 0;
    FUN_140012d98(local_c8);
    DAT_14040b498 = DAT_14040b498 + 9.0;
    local_188 = 1;
    local_198 = (undefined1 *)CONCAT71(local_198._1_7_,1);
    local_190 = uVar9;
    FUN_14021eea0(lVar4,0xccb887ff,0xccb887ff,0x41200000);
    FUN_1400300c8(lVar4,0x96);
    cVar2 = FUN_1400a15f4();
    if (cVar2 != '\0') {
      local_90 = 0xf;
      local_98 = 0;
      local_a8 = 0;
      local_88 = 0;
      local_c8[0] = 5;
      local_b8 = 0;
      local_d0 = 0xf;
      local_d8 = 0;
      local_e8 = 0;
      FUN_140004e60(&local_e8,"enter",5);
      lVar6 = FUN_1400a6e18();
      piVar7 = (int *)FUN_14006a704(lVar6 + 0x1088,&local_e8,local_c8);
      if (*piVar7 == 0) {
        *piVar7 = 5;
        piVar7[4] = 0;
        if (*(longlong *)(piVar7 + 0x10) != 0) {
          FUN_14000b018(*(longlong *)(piVar7 + 0x10),piVar7);
        }
      }
      iVar1 = piVar7[4];
      if (0xf < local_d0) {
        FUN_140004184(CONCAT71(uStack_e7,local_e8),local_d0 + 1,1);
      }
      local_d0 = 0xf;
      local_d8 = 0;
      local_e8 = 0;
      FUN_1400983f0(local_c8);
      if (iVar1 != 0) {
        FUN_14002dac4(lVar4,0xd);
      }
    }
  }
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(param_4);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(param_5);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(param_6);
  return;
}
