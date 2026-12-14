/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140035724(longlong param_1)

{
  longlong lVar1;
  int *piVar2;
  undefined8 uVar3;
  longlong lVar4;
  undefined1 auStack_2d8 [32];
  undefined4 local_2b8;
  undefined4 local_2a8 [2];
  undefined8 local_2a0;
  code *local_298;
  undefined4 uStack_290;
  longlong local_288;
  ulonglong local_280;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_278 [16];
  undefined8 local_268;
  undefined8 local_260;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_240 [32];
  undefined1 local_220 [56];
  undefined4 local_1e8 [4];
  undefined4 local_1d8;
  undefined4 local_1d4;
  undefined1 local_1c8;
  undefined8 local_1b8;
  undefined8 local_1b0;
  undefined8 local_1a8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_198 [32];
  undefined1 local_178 [80];
  undefined1 local_128 [56];
  undefined1 local_f0 [56];
  undefined1 local_b8 [56];
  undefined1 local_80 [56];
  ulonglong local_48;
  
  local_2a0 = 0xfffffffffffffffe;
  local_48 = DAT_1403fff60 ^ (ulonglong)auStack_2d8;
  FUN_140019f58();
  local_280 = 0xf;
  local_288 = 0;
  local_298 = (code *)((ulonglong)local_298 & 0xffffffffffffff00);
  FUN_140004e60(&local_298,"pos2d",5);
  piVar2 = (int *)FUN_14006a64c(*(longlong *)(param_1 + 0x40) + 0x88,&local_298);
  if (*piVar2 == 0) {
    *piVar2 = 3;
    piVar2[4] = 0;
    piVar2[5] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0xd8) = piVar2 + 4;
  if (0xf < local_280) {
    FUN_140004184(local_298,local_280 + 1,1);
  }
  local_280 = 0xf;
  local_288 = 0;
  local_298 = (code *)((ulonglong)local_298 & 0xffffffffffffff00);
  FUN_140004e60(&local_298,"size2d",6);
  piVar2 = (int *)FUN_14006a64c(*(longlong *)(param_1 + 0x40) + 0x88,&local_298);
  if (*piVar2 == 0) {
    *piVar2 = 3;
    piVar2[4] = 0;
    piVar2[5] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0xe8) = piVar2 + 4;
  if (0xf < local_280) {
    FUN_140004184(local_298,local_280 + 1,1);
  }
  local_280 = 0xf;
  local_288 = 0;
  local_298 = (code *)((ulonglong)local_298 & 0xffffffffffffff00);
  FUN_140004e60(&local_298,"scale2d",7);
  local_1b0 = 0xf;
  local_1b8 = 0;
  local_1c8 = 0;
  local_1a8 = 0;
  local_1e8[0] = 3;
  local_1d8 = 0x3f800000;
  local_1d4 = 0x3f800000;
  piVar2 = (int *)FUN_14006a704(*(longlong *)(param_1 + 0x40) + 0x88,&local_298,local_1e8);
  if (*piVar2 == 0) {
    *piVar2 = 3;
    piVar2[4] = 0;
    piVar2[5] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0x120) = piVar2 + 4;
  FUN_1400983f0(local_1e8);
  if (0xf < local_280) {
    FUN_140004184(local_298,local_280 + 1,1);
  }
  local_280 = 0xf;
  local_288 = 0;
  local_298 = (code *)((ulonglong)local_298 & 0xffffffffffffff00);
  FUN_140004e60(&local_298,"alignment",9);
  piVar2 = (int *)FUN_14006a64c(*(longlong *)(param_1 + 0x40) + 0x88,&local_298);
  if (*piVar2 == 0) {
    *piVar2 = 5;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0x128) = piVar2 + 4;
  if (0xf < local_280) {
    FUN_140004184(local_298,local_280 + 1,1);
  }
  local_280 = 0xf;
  local_288 = 0;
  local_298 = (code *)((ulonglong)local_298 & 0xffffffffffffff00);
  FUN_140004e60(&local_298,"color",5);
  local_1b0 = 0xf;
  local_1b8 = 0;
  local_1c8 = 0;
  local_1a8 = 0;
  local_1e8[0] = 5;
  local_1d8 = 0xffffffff;
  piVar2 = (int *)FUN_14006a704(*(longlong *)(param_1 + 0x40) + 0x88,&local_298,local_1e8);
  if (*piVar2 == 0) {
    *piVar2 = 5;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0xf8) = piVar2 + 4;
  FUN_1400983f0(local_1e8);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_298);
  local_280 = 0xf;
  local_288 = 0;
  local_298 = (code *)((ulonglong)local_298 & 0xffffffffffffff00);
  FUN_140004e60(&local_298,"colorMod",8);
  local_1b0 = 0xf;
  local_1b8 = 0;
  local_1c8 = 0;
  local_1a8 = 0;
  local_1e8[0] = 5;
  local_1d8 = 0xffffffff;
  piVar2 = (int *)FUN_14006a704(*(longlong *)(param_1 + 0x40) + 0x88,&local_298,local_1e8);
  if (*piVar2 == 0) {
    *piVar2 = 5;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0x100) = piVar2 + 4;
  FUN_1400983f0(local_1e8);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_298);
  local_280 = 0xf;
  local_288 = 0;
  local_298 = (code *)((ulonglong)local_298 & 0xffffffffffffff00);
  FUN_140004e60(&local_298,"alpha",5);
  FUN_14001989c(local_178,0x3f800000);
  piVar2 = (int *)FUN_14006a704(*(longlong *)(param_1 + 0x40) + 0x88,&local_298);
  if (*piVar2 == 0) {
    *piVar2 = 1;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0x108) = piVar2 + 4;
  FUN_1400983f0(local_178);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_298);
  local_298 = (code *)&DAT_140037814;
  uStack_290 = 0;
  local_288 = param_1;
  FUN_1400389b8(local_220);
  local_2a8[0] = 1;
  local_268 = 0;
  local_260 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_278,false,0);
  FUN_140004e60(local_278,"OnTouchEnd",10);
  uVar3 = FUN_14006a564(*(longlong *)(param_1 + 0x40) + 0x88,local_278);
  local_2b8 = 0;
  FUN_1400152b4(uVar3,local_240,local_2a8,local_220);
  FUN_140082dac(local_240);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278);
  FUN_140012d98(local_220);
  local_298 = FUN_140037820;
  uStack_290 = 0;
  local_288 = param_1;
  FUN_1400389b8(local_220);
  local_2a8[0] = 1;
  local_268 = 0;
  local_260 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_278,false,0);
  FUN_140004e60(local_278,"OnTouchStart",0xc);
  uVar3 = FUN_14006a564(*(longlong *)(param_1 + 0x40) + 0x88,local_278);
  local_2b8 = 0;
  FUN_1400152b4(uVar3,local_240,local_2a8,local_220);
  FUN_140082dac(local_240);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278);
  FUN_140012d98(local_220);
  local_298 = FUN_140037c78;
  uStack_290 = 0;
  local_288 = param_1;
  FUN_1400389b8(local_220);
  local_2a8[0] = 1;
  local_268 = 0;
  local_260 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_278,false,0);
  FUN_140004e60(local_278,"OnInput",7);
  uVar3 = FUN_14006a564(*(longlong *)(param_1 + 0x40) + 0x88,local_278);
  local_2b8 = 0;
  FUN_1400152b4(uVar3,local_240,local_2a8,local_220);
  FUN_140082dac(local_240);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278);
  FUN_140012d98(local_220);
  local_298 = FUN_14003820c;
  uStack_290 = 0;
  local_288 = param_1;
  FUN_1400389b8(local_220);
  local_2a8[0] = 1;
  local_268 = 0;
  local_260 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_278,false,0);
  FUN_140004e60(local_278,"OnLosingNativeGUIFocus",0x16);
  uVar3 = FUN_14006a564(*(longlong *)(param_1 + 0x40) + 0x88,local_278);
  local_2b8 = 0;
  FUN_1400152b4(uVar3,local_240,local_2a8,local_220);
  FUN_140082dac(local_240);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278);
  FUN_140012d98(local_220);
  local_298 = FUN_140037230;
  uStack_290 = 0;
  local_288 = param_1;
  FUN_1400389b8(local_220);
  local_2a8[0] = 1;
  local_268 = 0;
  local_260 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_278,false,0);
  FUN_140004e60(local_278,"ActivateKeyboard",0x10);
  lVar1 = param_1 + 0x48;
  uVar3 = FUN_14006a564(lVar1,local_278);
  local_2b8 = 0;
  FUN_1400152b4(uVar3,local_240,local_2a8,local_220);
  FUN_140082dac(local_240);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278);
  FUN_140012d98(local_220);
  local_298 = FUN_1400375cc;
  uStack_290 = 0;
  local_288 = param_1;
  FUN_1400389b8(local_220);
  local_2a8[0] = 1;
  local_268 = 0;
  local_260 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_278,false,0);
  FUN_140004e60(local_278,"CloseKeyboard",0xd);
  uVar3 = FUN_14006a564(lVar1,local_278);
  local_2b8 = 0;
  FUN_1400152b4(uVar3,local_240,local_2a8,local_220);
  FUN_140082dac(local_240);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278);
  FUN_140012d98(local_220);
  FUN_140019858(local_1e8,1);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278,"visible");
  piVar2 = (int *)FUN_14006a704(*(longlong *)(param_1 + 0x40) + 0x88,local_278,local_1e8);
  if (*piVar2 == 0) {
    *piVar2 = 5;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0x178) = piVar2 + 4;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278);
  FUN_1400983f0(local_1e8);
  FUN_140019858(local_1e8,0);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278,"getFocusOnEnter");
  piVar2 = (int *)FUN_14006a704(lVar1,local_278,local_1e8);
  if (*piVar2 == 0) {
    *piVar2 = 5;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0x180) = piVar2 + 4;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278);
  FUN_1400983f0(local_1e8);
  local_298 = FUN_1400385a4;
  uStack_290 = 0;
  local_288 = param_1;
  FUN_1400388c8(local_220,&local_298);
  local_2a8[0] = 1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278,"visible");
  uVar3 = FUN_14006a64c(*(longlong *)(param_1 + 0x40) + 0x88,local_278);
  uVar3 = FUN_140098474(uVar3);
  local_2b8 = 0;
  FUN_14001515c(uVar3,local_240,local_2a8,local_220);
  FUN_140082dac(local_240);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278);
  FUN_140012d10(local_220);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278,"hasFocus");
  piVar2 = (int *)FUN_14006a64c(lVar1,local_278);
  if (*piVar2 == 0) {
    *piVar2 = 5;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0x148) = piVar2 + 4;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278);
  FUN_140019858(local_1e8,0);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278,"disabled");
  piVar2 = (int *)FUN_14006a704(lVar1,local_278,local_1e8);
  if (*piVar2 == 0) {
    *piVar2 = 5;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0x160) = piVar2 + 4;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278);
  FUN_1400983f0(local_1e8);
  local_298 = FUN_140038604;
  uStack_290 = 0;
  local_288 = param_1;
  FUN_1400388c8(local_220,&local_298);
  local_2a8[0] = 1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278,"disabled");
  uVar3 = FUN_14006a64c(lVar1,local_278);
  uVar3 = FUN_140098474(uVar3);
  local_2b8 = 0;
  FUN_14001515c(uVar3,local_240,local_2a8,local_220);
  FUN_140082dac(local_240);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278);
  FUN_140012d10(local_220);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278,"visualStyle");
  uVar3 = FUN_140019858(local_178,0);
  piVar2 = (int *)FUN_14006a704(lVar1,local_278,uVar3);
  if (*piVar2 == 0) {
    *piVar2 = 5;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0x138) = piVar2 + 4;
  FUN_1400983f0(local_178);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278);
  local_298 = (code *)&LAB_1400385f4;
  uStack_290 = 0;
  local_288 = param_1;
  FUN_1400388c8(local_220,&local_298);
  local_2a8[0] = 1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278,"visualStyle");
  uVar3 = FUN_14006a64c(lVar1,local_278);
  uVar3 = FUN_140098474(uVar3);
  local_2b8 = 0;
  FUN_14001515c(uVar3,local_240,local_2a8,local_220);
  FUN_140082dac(local_240);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278);
  FUN_140012d10(local_220);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278,"textSize2d");
  piVar2 = (int *)FUN_14006a64c(lVar1,local_278);
  if (*piVar2 == 0) {
    *piVar2 = 3;
    piVar2[4] = 0;
    piVar2[5] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0xf0) = piVar2 + 4;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278,"textOffsetPos2d");
  uVar3 = FUN_1400198e0(local_178,0x40400000,0x40400000);
  piVar2 = (int *)FUN_14006a704(lVar1,local_278,uVar3);
  if (*piVar2 == 0) {
    *piVar2 = 3;
    piVar2[4] = 0;
    piVar2[5] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0xe0) = piVar2 + 4;
  FUN_1400983f0(local_178);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278,"cursorColor");
  uVar3 = FUN_140019858(local_178,0x89b5d1ff);
  piVar2 = (int *)FUN_14006a704(lVar1,local_278,uVar3);
  if (*piVar2 == 0) {
    *piVar2 = 5;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0x140) = piVar2 + 4;
  FUN_1400983f0(local_178);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278,"inputLengthMax");
  uVar3 = FUN_140019858(local_178,10);
  piVar2 = (int *)FUN_14006a704(lVar1,local_278,uVar3);
  if (*piVar2 == 0) {
    *piVar2 = 5;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0x150) = piVar2 + 4;
  FUN_1400983f0(local_178);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278,"borderColor");
  uVar3 = FUN_140019858(local_178,0xffffffff);
  piVar2 = (int *)FUN_14006a704(lVar1,local_278,uVar3);
  if (*piVar2 == 0) {
    *piVar2 = 5;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0x158) = piVar2 + 4;
  FUN_1400983f0(local_178);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278,"inputType");
  uVar3 = FUN_140019858(local_178,0);
  piVar2 = (int *)FUN_14006a704(lVar1,local_278,uVar3);
  if (*piVar2 == 0) {
    *piVar2 = 5;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0x168) = piVar2 + 4;
  FUN_1400983f0(local_178);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278,"filtering");
  uVar3 = FUN_140019858(local_178,0);
  piVar2 = (int *)FUN_14006a704(lVar1,local_278,uVar3);
  if (*piVar2 == 0) {
    *piVar2 = 5;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0x170) = piVar2 + 4;
  FUN_1400983f0(local_178);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_298,
             "truncateTextIfNeeded");
  uVar3 = FUN_140019858(local_1e8,0);
  piVar2 = (int *)FUN_14006a704(lVar1,&local_298,uVar3);
  if (*piVar2 == 0) {
    *piVar2 = 5;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0x188) = piVar2 + 4;
  FUN_1400983f0(local_1e8);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_298);
  local_298 = FUN_1400387fc;
  uStack_290 = 0;
  local_288 = param_1;
  FUN_1400388c8(local_128,&local_298);
  local_2a8[0] = 1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278,"truncateTextIfNeeded");
  uVar3 = FUN_14006a64c(lVar1,local_278);
  uVar3 = FUN_140098474(uVar3);
  local_2b8 = 0;
  FUN_14001515c(uVar3,local_220,local_2a8,local_128);
  FUN_140082dac(local_220);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_278);
  FUN_140012d10(local_128);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_198,"text");
  lVar4 = FUN_14006a64c(lVar1,local_198);
  *(longlong *)(param_1 + 0x110) = lVar4 + 0x20;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_198);
  local_298 = FUN_140036f5c;
  uStack_290 = 0;
  local_288 = param_1;
  FUN_1400388c8(local_f0,&local_298);
  local_2a8[0] = 1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_198,"text");
  uVar3 = FUN_14006a64c(lVar1,local_198);
  uVar3 = FUN_140098474(uVar3);
  local_2b8 = 0;
  FUN_14001515c(uVar3,local_220,local_2a8,local_f0);
  FUN_140082dac(local_220);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_198);
  FUN_140012d10(local_f0);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_240,"placeHolderText");
  lVar4 = FUN_14006a64c(lVar1,local_240);
  *(longlong *)(param_1 + 0x118) = lVar4 + 0x20;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_240);
  FUN_140019858(local_178,0);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_240,"font");
  piVar2 = (int *)FUN_14006a704(lVar1,local_240,local_178);
  if (*piVar2 == 0) {
    *piVar2 = 5;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0x130) = piVar2 + 4;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_240);
  FUN_1400983f0(local_178);
  local_298 = (code *)&LAB_140037220;
  uStack_290 = 0;
  local_288 = param_1;
  FUN_1400388c8(local_f0,&local_298);
  local_2a8[0] = 1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_240,"font");
  uVar3 = FUN_14006a64c(lVar1,local_240);
  uVar3 = FUN_140098474(uVar3);
  local_2b8 = 0;
  FUN_14001515c(uVar3,local_220,local_2a8,local_f0);
  FUN_140082dac(local_220);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_240);
  FUN_140012d10(local_f0);
  local_298 = (code *)&LAB_140037210;
  uStack_290 = 0;
  local_288 = param_1;
  FUN_1400388c8(local_128,&local_298);
  local_2a8[0] = 1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_240,"scale2d");
  uVar3 = FUN_14006a64c(*(longlong *)(param_1 + 0x40) + 0x88,local_240);
  uVar3 = FUN_140098474(uVar3);
  local_2b8 = 0;
  FUN_14001515c(uVar3,local_220,local_2a8,local_128);
  FUN_140082dac(local_220);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_240);
  FUN_140012d10(local_128);
  local_298 = FUN_140036ca0;
  uStack_290 = 0;
  local_288 = param_1;
  FUN_1400389b8(local_278,&local_298);
  local_2a8[0] = 1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_240,"OnRender");
  uVar3 = FUN_14006a564(*(longlong *)(param_1 + 0x40) + 0x88,local_240);
  local_2b8 = 0;
  FUN_1400152b4(uVar3,local_220,local_2a8,local_278);
  FUN_140082dac(local_220);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_240);
  FUN_140012d98(local_278);
  local_298 = FUN_1400378ac;
  uStack_290 = 0;
  local_288 = param_1;
  FUN_1400389b8(local_b8,&local_298);
  local_2a8[0] = 1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_240,"OnUpdate");
  uVar3 = FUN_14006a564(*(longlong *)(param_1 + 0x40) + 0x88,local_240);
  local_2b8 = 0;
  FUN_1400152b4(uVar3,local_220,local_2a8,local_b8);
  FUN_140082dac(local_220);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_240);
  FUN_140012d98(local_b8);
  local_298 = FUN_1400383c0;
  uStack_290 = 0;
  local_288 = param_1;
  FUN_1400389b8(local_80,&local_298);
  local_2a8[0] = 1;
  lVar4 = FUN_1400a2050();
  local_2b8 = 0;
  FUN_1400152b4(lVar4 + 0x148,local_220,local_2a8,local_80);
  FUN_140082dac(local_220);
  FUN_140012d98(local_80);
  local_298 = FUN_140038478;
  uStack_290 = 0;
  local_288 = param_1;
  FUN_1400389b8(local_1e8,&local_298);
  local_2a8[0] = 1;
  lVar4 = FUN_1400a2050();
  local_2b8 = 0;
  FUN_1400152b4(lVar4 + 0x120,local_220,local_2a8,local_1e8);
  FUN_140082dac(local_220);
  FUN_140012d98(local_1e8);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_198,"activateEmoticons");
  piVar2 = (int *)FUN_14006a64c(lVar1,local_198);
  if (*piVar2 == 0) {
    *piVar2 = 5;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0x1b0) = piVar2 + 4;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_198);
  return;
}
