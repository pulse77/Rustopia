
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

longlong FUN_140022b38(undefined8 param_1,
                      basic_string<char,std::char_traits<char>,std::allocator<char>_> *param_2,
                      basic_string<char,std::char_traits<char>,std::allocator<char>_> *param_3,
                      undefined4 param_4,undefined4 param_5,byte param_6,int param_7,
                      undefined4 param_8,char param_9)

{
  longlong lVar1;
  undefined8 uVar2;
  longlong lVar3;
  undefined4 *puVar4;
  longlong lVar5;
  int *piVar6;
  undefined4 uVar7;
  float fVar8;
  float fVar9;
  undefined1 auStack_1d8 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_1b8;
  int local_1a8;
  code *local_1a0;
  undefined1 local_198 [16];
  undefined8 local_188;
  undefined8 local_180;
  undefined1 local_178 [16];
  undefined8 local_168;
  undefined8 local_160;
  undefined1 local_158 [16];
  undefined8 local_148;
  undefined8 local_140;
  undefined1 local_138 [16];
  undefined8 local_128;
  undefined8 local_120;
  undefined8 local_118;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_110;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_108;
  undefined8 local_100;
  undefined8 uStack_f8;
  undefined8 local_f0;
  ulonglong local_e8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_e0;
  undefined7 uStack_df;
  undefined8 local_d0;
  ulonglong local_c8;
  undefined1 local_c0 [56];
  ulonglong local_88;
  
  local_118 = 0xfffffffffffffffe;
  local_88 = DAT_1403fff60 ^ (ulonglong)auStack_1d8;
  local_1a8 = param_7;
  local_e8 = 0xf;
  local_f0 = 0;
  local_100 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              ((ulonglong)local_100 & 0xffffffffffffff00);
  local_110 = param_2;
  local_108 = param_3;
  FUN_140004e60(&local_100,"interface/checkbox.rttex",0x18);
  uVar2 = FUN_140008a6c();
  lVar3 = FUN_14006970c(uVar2,&local_100,1);
  if (0xf < local_e8) {
    FUN_140004184(local_100,local_e8 + 1,1);
  }
  local_e8 = 0xf;
  local_f0 = 0;
  local_100 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              ((ulonglong)local_100 & 0xffffffffffffff00);
  if (lVar3 == 0) {
    FUN_140006740(
                 "Um, the couldn\'t be loaded.  Rebuild resources?  Filename is hardcoded to be interface/checkbox.rttex right now."
                 );
  }
  else {
    FUN_140080d10(lVar3,0);
  }
  if (param_9 == '\0') {
    local_1a0 = (code *)local_198;
    local_180 = 0xf;
    local_188 = 0;
    local_198[0] = (code)0x0;
    FUN_140004e60(local_198,"interface/checkbox.rttex");
    local_160 = 0xf;
    local_168 = 0;
    local_178[0] = 0;
    FUN_140004d38(local_178,param_2,0,0xffffffffffffffff);
    local_1b8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT44(local_1b8._4_4_,param_5);
    lVar3 = FUN_140021748(param_1,local_178,local_198,param_4);
  }
  else {
    local_100 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_158;
    local_140 = 0xf;
    local_148 = 0;
    local_158[0] = 0;
    FUN_140004e60(local_158,"interface/checkbox.rttex",0x18);
    local_120 = 0xf;
    local_128 = 0;
    local_138[0] = 0;
    FUN_140004d38(local_138,param_2,0,0xffffffffffffffff);
    local_1b8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT44(local_1b8._4_4_,param_5);
    lVar3 = FUN_140021458(param_1,local_138,local_158,param_4);
  }
  local_1b8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT44(local_1b8._4_4_,0xffffffff);
  FUN_1400288c8(lVar3,2,1,0xffffffff);
  local_e8 = 0xf;
  local_f0 = 0;
  local_100 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              ((ulonglong)local_100 & 0xffffffffffffff00);
  FUN_140004e60(&local_100,"checked",7);
  lVar1 = lVar3 + 0x88;
  puVar4 = (undefined4 *)FUN_14006a64c(lVar1,&local_100);
  *puVar4 = 5;
  puVar4[4] = (uint)param_6;
  if (*(longlong *)(puVar4 + 0x10) != 0) {
    FUN_14000b018(*(longlong *)(puVar4 + 0x10),puVar4);
  }
  if (0xf < local_e8) {
    FUN_140004184(local_100,local_e8 + 1,1);
  }
  local_100 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)0x0;
  uStack_f8 = 0;
  FUN_14002adc8(lVar3,&local_100);
  local_100 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)0x40a0000040a00000;
  uStack_f8 = 0x40a0000040a00000;
  FUN_14002adc8(lVar3,&local_100);
  local_c8 = 0xf;
  local_d0 = 0;
  local_e0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_e0,&DAT_14032540c,1);
  lVar5 = FUN_1400a2050();
  lVar5 = FUN_14005d91c((longlong)local_1a8 * 400 + 0x3a0 + lVar5,&local_100,&local_e0,param_8);
  fVar9 = *(float *)(lVar5 + 4);
  if (0xf < local_c8) {
    FUN_140004184(CONCAT71(uStack_df,local_e0),local_c8 + 1,1);
  }
  fVar9 = fVar9 + fVar9;
  local_100 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              CONCAT44(fVar9,fVar9);
  FUN_14002d574(lVar3,&local_100,0,0);
  if (param_6 != 0) {
    FUN_1400295cc(lVar3,0,1);
  }
  if (param_9 == '\0') {
    local_1a0 = FUN_140023974;
    FUN_14003132c(local_c0,&local_1a0);
    local_e8 = 0xf;
    local_f0 = 0;
    local_100 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                ((ulonglong)local_100 & 0xffffffffffffff00);
    FUN_140004e60(&local_100,"OnButtonSelected",0x10);
    uVar2 = FUN_14006a564(lVar1,&local_100);
    FUN_14003175c(uVar2,&local_e0,local_c0,0);
    FUN_140082dac(&local_e0);
    if (0xf < local_e8) {
      FUN_140004184(local_100,local_e8 + 1,1);
    }
    local_e8 = 0xf;
    local_f0 = 0;
    local_100 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                ((ulonglong)local_100 & 0xffffffffffffff00);
    FUN_140012d98(local_c0);
  }
  local_c8 = 0xf;
  local_d0 = 0;
  local_e0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_e0,"size2d",6);
  piVar6 = (int *)FUN_14006a64c(lVar1,&local_e0);
  if (*piVar6 == 0) {
    *piVar6 = 3;
    piVar6[4] = 0;
    piVar6[5] = 0;
    if (*(longlong *)(piVar6 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar6 + 0x10),piVar6);
    }
  }
  fVar9 = (float)piVar6[4];
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_e0);
  local_100 = &local_e0;
  local_1a0 = (code *)local_c0;
  local_c8 = 0xf;
  local_d0 = 0;
  local_e0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004d38(&local_e0,param_3,0,0xffffffffffffffff);
  uVar2 = FUN_14001fda8(local_c0,"_text",param_2);
  uVar7 = FUN_140090fd4(0x40400000);
  fVar8 = (float)FUN_140090fa8(0x41000000);
  local_1b8 = &local_e0;
  uVar2 = FUN_140020ff8(lVar3,uVar2,fVar8 + fVar9,uVar7);
  FUN_14002a7c4(uVar2,local_1a8,param_8);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(param_2);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(param_3);
  return lVar3;
}


