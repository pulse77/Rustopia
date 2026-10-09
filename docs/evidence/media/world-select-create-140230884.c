
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

longlong FUN_140230884(undefined8 param_1,undefined8 param_2)

{
  int iVar1;
  undefined8 uVar2;
  longlong lVar3;
  longlong lVar4;
  int *piVar5;
  undefined8 uVar6;
  undefined4 *puVar7;
  longlong lVar8;
  float fVar9;
  undefined4 uVar10;
  undefined4 uVar11;
  undefined4 uVar12;
  float fVar13;
  undefined1 auStack_298 [32];
  undefined8 local_278;
  float local_270;
  uint local_268;
  uint local_258;
  uint local_254;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_250 [2];
  float local_240;
  float local_23c;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_238;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_230 [16];
  undefined8 local_220;
  undefined8 local_218;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_210 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_1f0 [16];
  undefined8 local_1e0;
  undefined8 local_1d8;
  undefined1 local_1d0 [16];
  undefined8 local_1c0;
  undefined8 local_1b8;
  undefined8 local_1b0;
  undefined1 local_1a8 [8];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_1a0 [16];
  undefined8 local_190;
  undefined8 local_188;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_180;
  undefined7 uStack_17f;
  undefined8 local_170;
  ulonglong local_168;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_160 [16];
  undefined8 local_150;
  undefined8 local_148;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_140 [16];
  undefined8 local_130;
  undefined8 local_128;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_120 [16];
  undefined8 local_110;
  undefined8 local_108;
  undefined1 local_100 [56];
  undefined4 local_c8 [8];
  undefined1 local_a8;
  undefined8 local_98;
  undefined8 local_90;
  undefined8 local_88;
  ulonglong local_78;

  local_1b0 = 0xfffffffffffffffe;
  local_78 = DAT_1403fff60 ^ (ulonglong)auStack_298;
  local_168 = 0xf;
  local_170 = 0;
  local_180 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_180,"WorldSelectMenu",0xf);
  uVar2 = FUN_140008a50();
  FUN_14001dc6c(uVar2,&local_180);
  if (0xf < local_168) {
    FUN_140004184(CONCAT71(uStack_17f,local_180),local_168 + 1,1);
  }
  FUN_14020a9ec();
  local_168 = 0xf;
  local_170 = 0;
  local_180 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_180,"WorldSelectMenu",0xf);
  uVar2 = FUN_140008a50();
  lVar3 = FUN_14001dc6c(uVar2,&local_180);
  if (0xf < local_168) {
    FUN_140004184(CONCAT71(uStack_17f,local_180),local_168 + 1,1);
  }
  if (lVar3 == 0) {
    FUN_1401ff664();
    local_250[0] = local_1f0;
    local_1d8 = 0xf;
    local_1e0 = 0;
    local_1f0[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_1f0,"interface/large/generic_menu.rttex",0x22);
    local_1b8 = 0xf;
    local_1c0 = 0;
    local_1d0[0] = 0;
    FUN_140004e60(local_1d0,"WorldSelectMenu",0xf);
    local_278._0_4_ = 0;
    lVar4 = FUN_140021458(param_1,local_1d0,local_1f0,0);
    DAT_14040b6a8 = DAT_14040b6a8 + 0.0;
    uVar2 = FUN_1400900d4(&local_238);
    FUN_14002d574(lVar4,uVar2,0,0);
    local_250[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)0x0;
    uVar2 = FUN_1400900d4(&local_238);
    local_278 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                ((ulonglong)local_278._4_4_ << 0x20);
    FUN_140021bc4(lVar4,local_250,uVar2,0x5a);
    FUN_140091160(&local_240,0x42340000,0x41200000);
    FUN_140091160(local_1a8,0x44748000,0x436a0000);
    DAT_14040b6a4 = DAT_14040b6a4 + 1;
    FUN_1400910dc();
    FUN_1400302f0(&local_254,&local_258,0x41a00000);
    lVar8 = (longlong)(int)local_254;
    lVar3 = FUN_1400a2050();
    FUN_14005ef08(lVar8 * 400 + 0x3a0 + lVar3,local_258);
    local_23c = DAT_14040b534 + DAT_14040b58c;
    fVar9 = (float)FUN_1400910b0();
    local_23c = local_23c + fVar9;
    local_238 = local_230;
    local_218 = 0xf;
    local_220 = 0;
    local_230[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_230,"World Name: ",0xc);
    local_148 = 0xf;
    local_150 = 0;
    local_160[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_160,&DAT_14035ec68,4);
    local_278 = local_230;
    lVar3 = FUN_140020ff8(lVar4,local_160,local_240,local_23c + 2.0);
    FUN_14002a7c4(lVar3,local_254,local_258);
    local_168 = 0xf;
    local_170 = 0;
    local_180 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_180,"size2d",6);
    piVar5 = (int *)FUN_14006a64c(lVar3 + 0x88,&local_180);
    if (*piVar5 == 0) {
      *piVar5 = 3;
      piVar5[4] = 0;
      piVar5[5] = 0;
      if (*(longlong *)(piVar5 + 0x10) != 0) {
        FUN_14000b018(*(longlong *)(piVar5 + 0x10),piVar5);
      }
    }
    fVar9 = (float)piVar5[4];
    if (0xf < local_168) {
      FUN_140004184(CONCAT71(uStack_17f,local_180),local_168 + 1,1);
    }
    DAT_14040b6a8 = DAT_14040b6a8 + 8.0;
    local_238 = local_160;
    local_128 = 0xf;
    local_130 = 0;
    local_140[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_140,"START",5);
    local_168 = 0xf;
    local_170 = 0;
    local_180 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_180,"lastworld",9);
    local_250[0] = local_230;
    local_90 = 0xf;
    local_98 = 0;
    local_a8 = 0;
    local_c8[0] = 0;
    local_88 = 0;
    FUN_1400985f0(local_c8,local_140);
    lVar3 = FUN_1400a6e18();
    lVar3 = FUN_14006a704(lVar3 + 0x1088,&local_180,local_c8);
    local_148 = 0xf;
    local_150 = 0;
    local_160[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004d38(local_160,lVar3 + 0x20,0,0xffffffffffffffff);
    local_218 = 0xf;
    local_220 = 0;
    local_230[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_230,"name_input_box",0xe);
    iVar1 = FUN_14008fc68();
    local_270 = (float)iVar1 * 0.6;
    local_268 = 0;
    local_278 = local_160;
    uVar2 = FUN_1400227c0(lVar4,local_230,fVar9 + local_240 + 5.0,local_23c);
    FUN_1400983f0(local_c8);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_180);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_140);
    local_108 = 0xf;
    local_110 = 0;
    local_120[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_120,"InputTextRender");
    lVar3 = FUN_14001e44c(uVar2,local_120);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_120);
    local_250[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_14023224c;
    FUN_14003132c(local_100);
    local_190 = 0;
    local_188 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_1a0,false,0);
    FUN_140004e60(local_1a0,"OnInputChange",0xd);
    lVar3 = lVar3 + 0x48;
    uVar6 = FUN_14006a564(lVar3,local_1a0);
    FUN_14003175c(uVar6,local_210,local_100,0);
    FUN_140082dac(local_210);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_1a0);
    FUN_140012d98(local_100);
    local_250[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_1402325c4;
    FUN_14003132c(local_100);
    local_190 = 0;
    local_188 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_1a0,false,0);
    FUN_140004e60(local_1a0,"OnUpdate",8);
    uVar6 = FUN_14006a564(lVar4 + 0x88,local_1a0);
    FUN_14003175c(uVar6,local_210,local_100,0);
    FUN_140082dac(local_210);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_1a0);
    FUN_140012d98(local_100);
    if (DAT_14040b6a8 < 163.676) {
      DAT_14040b6a4 = DAT_14040b6a4 - DAT_14040b6a0;
    }
    local_190 = 0;
    local_188 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_1a0,false,0);
    FUN_140004e60(local_1a0,"truncateTextIfNeeded");
    puVar7 = (undefined4 *)FUN_14006a64c(lVar3);
    *puVar7 = 5;
    puVar7[4] = 1;
    if (*(longlong *)(puVar7 + 0x10) != 0) {
      FUN_14000b018();
    }
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_1a0);
    local_190 = 0;
    local_188 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_1a0,false,0);
    FUN_140004e60(local_1a0,"borderColor");
    puVar7 = (undefined4 *)FUN_14006a64c(lVar3);
    *puVar7 = 5;
    puVar7[4] = 0;
    if (*(longlong *)(puVar7 + 0x10) != 0) {
      FUN_14000b018();
    }
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_1a0);
    DAT_14040b6a4 = DAT_14040b6a4 - ((int)DAT_14040b6a0 + (int)DAT_14040b6a8);
    local_190 = 0;
    local_188 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_1a0,false,0);
    FUN_140004e60(local_1a0,"filtering");
    puVar7 = (undefined4 *)FUN_14006a64c(lVar3);
    *puVar7 = 5;
    puVar7[4] = 1;
    if (*(longlong *)(puVar7 + 0x10) != 0) {
      FUN_14000b018();
    }
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_1a0);
    local_190 = 0;
    local_188 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_1a0,false,0);
    FUN_140004e60(local_1a0,"inputLengthMax",0xe);
    puVar7 = (undefined4 *)FUN_14006a64c(lVar3,local_1a0);
    *puVar7 = 5;
    puVar7[4] = 0x20;
    if (*(longlong *)(puVar7 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(puVar7 + 0x10),puVar7);
    }
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_1a0);
    DAT_14040b6a8 = DAT_14040b6a8 + 3.0;
    FUN_14002a7c4(uVar2,local_254,local_258);
    DAT_14040b6a4 = DAT_14040b6a4 + 1;
    local_268 = local_254;
    local_270 = (float)local_258;
    local_278 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT71(local_278._1_7_,1);
    FUN_14021eea0(uVar2,0xccb887ff,0xccb887ff,0x41200000);
    FUN_1400910dc();
    DAT_14040b6a4 = DAT_14040b6a4 - ((int)DAT_14040b6a0 + (int)DAT_14040b6a8);
    local_254 = 1;
    local_258 = 0x3f800000;
    uVar10 = FUN_1400910b0();
    FUN_1400302f0(&local_254,&local_258,0x41100000);
    local_238 = local_210;
    local_250[0] = local_120;
    uVar2 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_210,"Enter World")
    ;
    uVar6 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_120,"Start");
    uVar11 = FUN_1400910b0();
    uVar12 = FUN_1400910dc();
    local_270 = (float)((uint)local_270 & 0xffffff00);
    local_278 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)uVar2;
    lVar3 = FUN_140021288(lVar4,uVar6,uVar12,uVar11);
    DAT_14040b6a4 = DAT_14040b6a4 + 1;
    local_250[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_140232b2c;
    FUN_14003132c(local_100,local_250);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_1a0,"OnButtonSelected");
    uVar2 = FUN_14006a564(lVar3 + 0x88,local_1a0);
    FUN_14003175c(uVar2,local_140,local_100,0);
    FUN_140082dac(local_140);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_1a0);
    FUN_140012d98(local_100);
    FUN_14002a7c4(lVar3,local_254,local_258);
    local_268 = local_254;
    local_270 = (float)local_258;
    local_278 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT71(local_278._1_7_,1);
    DAT_14040b6c8 = FUN_14021eea0(lVar3,0xccb887ff,0xccb887ff,uVar10);
    FUN_1400300c8(lVar3,0x96);
    FUN_14002dac4(lVar3,0xd);
    DAT_14040b6a8 = DAT_14040b6a8 + 3.0;
    FUN_14002b8d0(lVar3,1000);
    local_238 = local_210;
    local_250[0] = local_120;
    DAT_14040b6c0 = lVar3;
    uVar2 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_210,"Back");
    uVar6 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_120,"Back");
    uVar11 = FUN_1400910b0();
    uVar12 = FUN_1400910dc();
    local_270 = (float)((uint)local_270 & 0xffffff00);
    local_278 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)uVar2;
    lVar3 = FUN_140021288(lVar4,uVar6,uVar12,uVar11);
    if (DAT_14040b6a8 < 12.3508) {
      DAT_14040b6a4 = DAT_14040b6a4 - DAT_14040b6a0;
    }
    local_250[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)FUN_140232b2c;
    FUN_14003132c(local_100,local_250);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_1a0,"OnButtonSelected");
    uVar2 = FUN_14006a564(lVar3 + 0x88,local_1a0);
    FUN_14003175c(uVar2,local_140,local_100,0);
    FUN_140082dac(local_140);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_1a0);
    FUN_140012d98(local_100);
    DAT_14040b6a4 = DAT_14040b6a4 + 0x47;
    FUN_14002a7c4(lVar3,local_254,local_258);
    DAT_14040b6a4 = DAT_14040b6a4 - ((int)DAT_14040b6a0 + (int)DAT_14040b6a8);
    local_268 = local_254;
    local_270 = (float)local_258;
    local_278 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT71(local_278._1_7_,1);
    FUN_14021eea0(lVar3,0xccb887ff,0xccb887ff,uVar10);
    FUN_1400300c8(lVar3,0x96);
    FUN_14002dac4(lVar3,500000);
    FUN_1400302f0(&local_254,&local_258,0x41c80000);
    local_238 = local_210;
    local_250[0] = local_1a0;
    uVar2 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            basic_string<char,std::char_traits<char>,std::allocator<char>_>
                      (local_210,"Enter a unique name to create world");
    uVar6 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_1a0,"txtStatus");
    fVar13 = (float)FUN_1400910b0();
    local_278 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)uVar2;
    DAT_14040b6b8 = FUN_140020ff8(lVar4,uVar6,fVar9 + local_240 + 5.0,local_23c - fVar13);
    FUN_14002a7c4(DAT_14040b6b8,local_254,local_258);
    DAT_14040b6a4 = DAT_14040b6a4 + 0x3c;
    FUN_140234078(param_2);
    DAT_14040b6a4 = DAT_14040b6a4 + 1;
    FUN_140024664(lVar4,1,500,0);
    local_238 = local_210;
    uVar2 = FUN_1400a6e18();
    uVar2 = FUN_1402346d4(uVar2,local_210);
    uVar6 = FUN_1400a2098();
    local_278 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT44(local_278._4_4_,1);
    FUN_140067458(uVar6,0x31,uVar2,200);
    DAT_14040b6a1 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_160,"text");
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_140,"InputTextRender");
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_120,"name_input_box");
    uVar2 = FUN_140008a50();
    uVar2 = FUN_14001dc6c(uVar2,local_120);
    lVar3 = FUN_14001e44c(uVar2,local_140);
    lVar3 = FUN_14006a64c(lVar3 + 0x48);
    local_190 = 0;
    local_188 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_1a0,false,0);
    FUN_140004d38(local_1a0,lVar3 + 0x20,0,0xffffffffffffffff);
    FUN_140231bec(local_1a0,0,1);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_120);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_140);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_160);
    DAT_14040b6a4 = DAT_14040b6a4 + 1;
  }
  else {
    FUN_140234078(param_2);
    lVar4 = 0;
  }
  return lVar4;
}
