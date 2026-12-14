/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8
FUN_1401ef618(undefined8 param_1,float *param_2,float *param_3,
             basic_string<char,std::char_traits<char>,std::allocator<char>_> *param_4,
             basic_string<char,std::char_traits<char>,std::allocator<char>_> *param_5,
             basic_string<char,std::char_traits<char>,std::allocator<char>_> *param_6,int param_7)

{
  undefined8 uVar1;
  float *pfVar2;
  longlong lVar3;
  undefined8 uVar4;
  undefined4 *puVar5;
  longlong lVar6;
  float fVar7;
  float fVar8;
  float fVar9;
  float fVar10;
  undefined1 auStack_1c8 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_1a8;
  float local_1a0;
  undefined4 local_198;
  int local_188;
  undefined4 local_184;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_180;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_178;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_170;
  float local_168;
  float local_164;
  float local_158;
  float local_154;
  undefined8 local_148;
  undefined1 local_140 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_120;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_118;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_110;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_108;
  undefined7 uStack_107;
  undefined8 local_f8;
  ulonglong local_f0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_e8;
  undefined7 uStack_e7;
  undefined8 local_d8;
  ulonglong local_d0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_c8;
  undefined7 uStack_c7;
  undefined8 local_b8;
  ulonglong local_b0;
  ulonglong local_a8;
  
  local_148 = 0xfffffffffffffffe;
  local_a8 = DAT_1403fff60 ^ (ulonglong)auStack_1c8;
  local_118 = param_5;
  local_178 = param_6;
  local_110 = param_6;
  fVar10 = param_2[1] + 5.0;
  param_2[1] = fVar10;
  fVar9 = *param_2 + 10.0;
  local_188 = 0;
  local_120 = param_4;
  FUN_1401e36cc(&local_188,&local_184);
  if (*(longlong *)(param_5 + 0x10) != 0) {
    local_180 = &local_e8;
    local_b0 = 0xf;
    local_b8 = 0;
    local_c8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    local_170 = &local_c8;
    FUN_140004d38(&local_c8,param_5,0,0xffffffffffffffff);
    local_d0 = 0xf;
    local_d8 = 0;
    local_e8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_e8,"label",5);
    fVar7 = (float)FUN_1400910b0(0x40a00000);
    local_1a8 = &local_c8;
    uVar1 = FUN_140020ff8(param_1,&local_e8,fVar9,fVar7 + fVar10);
    DAT_14040b498 = DAT_14040b498 + 8.0;
    FUN_14002a7c4(uVar1,local_188,local_184);
    pfVar2 = (float *)FUN_14002f180(&local_180,uVar1);
    fVar9 = fVar9 + *pfVar2 + 10.0;
  }
  local_d0 = 0xf;
  local_d8 = 0;
  local_e8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_e8,&DAT_14035382c,1);
  lVar6 = (longlong)local_188;
  lVar3 = FUN_1400a2050();
  pfVar2 = (float *)FUN_14005d91c(lVar6 * 400 + 0x3a0 + lVar3,&local_180,&local_e8,local_184);
  fVar7 = *pfVar2;
  if (0xf < local_d0) {
    FUN_140004184(CONCAT71(uStack_e7,local_e8),local_d0 + 1,1);
  }
  fVar7 = (float)param_7 * fVar7;
  if (*param_3 <= fVar7 + fVar9 + 10.0) {
    fVar7 = (*param_3 - fVar9) - 20.0;
    DAT_14040b494 = DAT_14040b494 - ((int)DAT_14040b490 + (int)DAT_14040b498);
  }
  lVar6 = (longlong)local_188;
  lVar3 = FUN_1400a2050();
  fVar8 = (float)FUN_14005ef08(lVar6 * 400 + 0x3a0 + lVar3,local_184);
  local_164 = 30.0;
  if (30.0 <= fVar8 * 1.3) {
    local_164 = fVar8 * 1.3;
  }
  local_168 = fVar7 + 10.0;
  local_1a8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              ((ulonglong)local_1a8 & 0xffffffff00000000);
  local_158 = fVar9;
  local_154 = fVar10;
  uVar1 = FUN_140021bc4(param_1,&local_158,&local_168,0x9f7d27a0);
  local_b0 = 0xf;
  local_b8 = 0;
  local_c8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_c8,"game/gui_box_white.rttex",0x18);
  local_d0 = 0xf;
  local_d8 = 0;
  local_e8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_e8,"bmpBorderFileName",0x11);
  local_f0 = 0xf;
  local_f8 = 0;
  local_108 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_108,"RectRender",10);
  lVar3 = FUN_14001e44c(uVar1,&local_108,0);
  uVar4 = FUN_14006a64c(lVar3 + 0x48,&local_e8);
  FUN_1400985f0(uVar4,&local_c8);
  if (0xf < local_f0) {
    FUN_140004184(CONCAT71(uStack_107,local_108),local_f0 + 1,1);
  }
  local_f0 = 0xf;
  local_f8 = 0;
  local_108 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  if (0xf < local_d0) {
    FUN_140004184(CONCAT71(uStack_e7,local_e8),local_d0 + 1,1);
  }
  local_d0 = 0xf;
  local_d8 = 0;
  local_e8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  if (0xf < local_b0) {
    FUN_140004184(CONCAT71(uStack_c7,local_c8),local_b0 + 1,1);
  }
  local_b0 = 0xf;
  local_b8 = 0;
  local_c8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_c8,"borderColor",0xb);
  local_d0 = 0xf;
  local_d8 = 0;
  local_e8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_e8,"RectRender",10);
  lVar3 = FUN_14001e44c(uVar1,&local_e8,0);
  puVar5 = (undefined4 *)FUN_14006a64c(lVar3 + 0x48,&local_c8);
  *puVar5 = 5;
  puVar5[4] = 0xccb887ff;
  if (*(longlong *)(puVar5 + 0x10) != 0) {
    FUN_14000b018(*(longlong *)(puVar5 + 0x10),puVar5);
  }
  if (0xf < local_d0) {
    FUN_140004184(CONCAT71(uStack_e7,local_e8),local_d0 + 1,1);
  }
  local_d0 = 0xf;
  local_d8 = 0;
  local_e8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_c8);
  local_b0 = 0xf;
  local_b8 = 0;
  local_c8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  local_180 = &local_c8;
  FUN_140004d38(&local_c8,local_178,0,0xffffffffffffffff);
  uVar4 = FUN_14001fda8(local_140,"input_string|",param_4);
  local_1a0 = fVar7 - 10.0;
  local_198 = 0;
  local_1a8 = &local_c8;
  uVar4 = FUN_1400227c0(uVar1,uVar4,0x41000000,0x40400000);
  FUN_14002a7c4(uVar4,local_188,local_184);
  DAT_14040b494 = DAT_14040b494 + 1;
  local_d0 = 0xf;
  local_d8 = 0;
  local_e8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_e8,"InputTextRender",0xf);
  lVar3 = FUN_14001e44c(uVar4,&local_e8,0);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_e8);
  local_f0 = 0xf;
  local_f8 = 0;
  local_108 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_108,"truncateTextIfNeeded");
  lVar3 = lVar3 + 0x48;
  puVar5 = (undefined4 *)FUN_14006a64c(lVar3);
  *puVar5 = 5;
  puVar5[4] = 1;
  if (*(longlong *)(puVar5 + 0x10) != 0) {
    FUN_14000b018();
  }
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_108);
  local_f8 = 0;
  local_f0 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_108,false,0);
  FUN_140004e60(&local_108,"borderColor");
  puVar5 = (undefined4 *)FUN_14006a64c(lVar3);
  *puVar5 = 5;
  puVar5[4] = 0;
  if (*(longlong *)(puVar5 + 0x10) != 0) {
    FUN_14000b018();
  }
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_108);
  DAT_14040b494 = DAT_14040b494 - ((int)DAT_14040b490 + (int)DAT_14040b498);
  local_f8 = 0;
  local_f0 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_108,false,0);
  FUN_140004e60(&local_108,"inputType");
  puVar5 = (undefined4 *)FUN_14006a64c(lVar3);
  *puVar5 = 5;
  puVar5[4] = 3;
  if (*(longlong *)(puVar5 + 0x10) != 0) {
    FUN_14000b018();
  }
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_108);
  DAT_14040b494 = DAT_14040b494 - ((int)DAT_14040b490 + (int)DAT_14040b498);
  local_f8 = 0;
  local_f0 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_108,false,0);
  FUN_140004e60(&local_108,"filtering");
  puVar5 = (undefined4 *)FUN_14006a64c(lVar3);
  *puVar5 = 5;
  puVar5[4] = 1;
  if (*(longlong *)(puVar5 + 0x10) != 0) {
    FUN_14000b018();
  }
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_108);
  local_f8 = 0;
  local_f0 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_108,false,0);
  FUN_140004e60(&local_108,"inputLengthMax");
  puVar5 = (undefined4 *)FUN_14006a64c(lVar3);
  *puVar5 = 5;
  puVar5[4] = param_7;
  if (*(longlong *)(puVar5 + 0x10) != 0) {
    FUN_14000b018();
  }
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_108);
  lVar6 = FUN_1400a6e18();
  if (0x28 < *(int *)(lVar6 + 0x1358)) {
    local_f8 = 0;
    local_f0 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_108,false,0);
    FUN_140004e60(&local_108,"activateEmoticons",0x11);
    puVar5 = (undefined4 *)FUN_14006a64c(lVar3,&local_108);
    *puVar5 = 5;
    puVar5[4] = 1;
    if (*(longlong *)(puVar5 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(puVar5 + 0x10),puVar5);
    }
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_108);
  }
  FUN_14002e994(uVar4);
  lVar3 = FUN_14002f180(&local_180,uVar1);
  param_2[1] = *(float *)(lVar3 + 4) + param_2[1];
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(param_4);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(param_5);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_178);
  return uVar4;
}
