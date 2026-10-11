/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14004c424(longlong param_1)

{
  longlong lVar1;
  int *piVar2;
  longlong lVar3;
  undefined8 uVar4;
  undefined1 auStack_138 [32];
  undefined4 local_118;
  undefined4 local_108 [2];
  undefined1 local_100 [32];
  undefined8 local_e0;
  code *local_d8;
  undefined4 uStack_d0;
  longlong local_c8;
  ulonglong local_c0;
  undefined4 local_b8 [4];
  undefined4 local_a8;
  undefined4 local_a4;
  undefined1 local_98;
  undefined8 local_88;
  undefined8 local_80;
  undefined8 local_78;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_68 [32];
  ulonglong local_48;

  local_e0 = 0xfffffffffffffffe;
  local_48 = DAT_1403fff60 ^ (ulonglong)auStack_138;
  FUN_140019f58();
  local_c0 = 0xf;
  local_c8 = 0;
  local_d8 = (code *)((ulonglong)local_d8 & 0xffffffffffffff00);
  FUN_140004e60(&local_d8,"pos2d",5);
  piVar2 = (int *)FUN_14006a64c(*(longlong *)(param_1 + 0x40) + 0x88,&local_d8);
  if (*piVar2 == 0) {
    *piVar2 = 3;
    piVar2[4] = 0;
    piVar2[5] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0xd8) = piVar2 + 4;
  if (0xf < local_c0) {
    FUN_140004184(local_d8,local_c0 + 1,1);
  }
  local_c0 = 0xf;
  local_c8 = 0;
  local_d8 = (code *)((ulonglong)local_d8 & 0xffffffffffffff00);
  FUN_140004e60(&local_d8,"size2d",6);
  piVar2 = (int *)FUN_14006a64c(*(longlong *)(param_1 + 0x40) + 0x88,&local_d8);
  if (*piVar2 == 0) {
    *piVar2 = 3;
    piVar2[4] = 0;
    piVar2[5] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0xe0) = piVar2 + 4;
  if (0xf < local_c0) {
    FUN_140004184(local_d8,local_c0 + 1,1);
  }
  local_c0 = 0xf;
  local_c8 = 0;
  local_d8 = (code *)((ulonglong)local_d8 & 0xffffffffffffff00);
  FUN_140004e60(&local_d8,"scale2d",7);
  local_80 = 0xf;
  local_88 = 0;
  local_98 = 0;
  local_78 = 0;
  local_b8[0] = 3;
  local_a8 = 0x3f800000;
  local_a4 = 0x3f800000;
  piVar2 = (int *)FUN_14006a704(*(longlong *)(param_1 + 0x40) + 0x88,&local_d8,local_b8);
  if (*piVar2 == 0) {
    *piVar2 = 3;
    piVar2[4] = 0;
    piVar2[5] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0x108) = piVar2 + 4;
  FUN_1400983f0(local_b8);
  if (0xf < local_c0) {
    FUN_140004184(local_d8,local_c0 + 1,1);
  }
  local_c0 = 0xf;
  local_c8 = 0;
  local_d8 = (code *)((ulonglong)local_d8 & 0xffffffffffffff00);
  FUN_140004e60(&local_d8,"rotation",8);
  piVar2 = (int *)FUN_14006a64c(*(longlong *)(param_1 + 0x40) + 0x88,&local_d8);
  if (*piVar2 == 0) {
    *piVar2 = 1;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0x130) = piVar2 + 4;
  if (0xf < local_c0) {
    FUN_140004184(local_d8,local_c0 + 1,1);
  }
  local_c0 = 0xf;
  local_c8 = 0;
  local_d8 = (code *)((ulonglong)local_d8 & 0xffffffffffffff00);
  FUN_140004e60(&local_d8,"alignment",9);
  piVar2 = (int *)FUN_14006a64c(*(longlong *)(param_1 + 0x40) + 0x88,&local_d8);
  if (*piVar2 == 0) {
    *piVar2 = 5;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0x110) = piVar2 + 4;
  if (0xf < local_c0) {
    FUN_140004184(local_d8,local_c0 + 1,1);
  }
  local_c0 = 0xf;
  local_c8 = 0;
  local_d8 = (code *)((ulonglong)local_d8 & 0xffffffffffffff00);
  FUN_140004e60(&local_d8,"color",5);
  local_80 = 0xf;
  local_88 = 0;
  local_98 = 0;
  local_78 = 0;
  local_b8[0] = 5;
  local_a8 = 0xffffffff;
  piVar2 = (int *)FUN_14006a704(*(longlong *)(param_1 + 0x40) + 0x88,&local_d8,local_b8);
  if (*piVar2 == 0) {
    *piVar2 = 5;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0xe8) = piVar2 + 4;
  FUN_1400983f0(local_b8);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_d8);
  local_c0 = 0xf;
  local_c8 = 0;
  local_d8 = (code *)((ulonglong)local_d8 & 0xffffffffffffff00);
  FUN_140004e60(&local_d8,"colorMod",8);
  local_80 = 0xf;
  local_88 = 0;
  local_98 = 0;
  local_78 = 0;
  local_b8[0] = 5;
  local_a8 = 0xffffffff;
  piVar2 = (int *)FUN_14006a704(*(longlong *)(param_1 + 0x40) + 0x88);
  if (*piVar2 == 0) {
    *piVar2 = 5;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018();
    }
  }
  *(int **)(param_1 + 0xf0) = piVar2 + 4;
  FUN_1400983f0(local_b8);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_d8);
  local_c8 = 0;
  local_c0 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_d8,false,0);
  FUN_140004e60(&local_d8,"alpha",5);
  FUN_14001989c(local_b8,0x3f800000);
  piVar2 = (int *)FUN_14006a704(*(longlong *)(param_1 + 0x40) + 0x88,&local_d8);
  if (*piVar2 == 0) {
    *piVar2 = 1;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0xf8) = piVar2 + 4;
  FUN_1400983f0(local_b8);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_d8);
  FUN_140019858(local_b8);
  local_c8 = 0;
  local_c0 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_d8,false,0);
  FUN_140004e60(&local_d8,"visible",7);
  piVar2 = (int *)FUN_14006a704(*(longlong *)(param_1 + 0x40) + 0x88);
  if (*piVar2 == 0) {
    *piVar2 = 5;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018();
    }
  }
  *(int **)(param_1 + 0x138) = piVar2 + 4;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_d8);
  FUN_1400983f0(local_b8);
  FUN_140019858(local_b8);
  local_c8 = 0;
  local_c0 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_d8,false,0);
  FUN_140004e60(&local_d8,"disabled",8);
  lVar1 = param_1 + 0x48;
  piVar2 = (int *)FUN_14006a704(lVar1);
  if (*piVar2 == 0) {
    *piVar2 = 5;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018();
    }
  }
  *(int **)(param_1 + 0x140) = piVar2 + 4;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_d8);
  FUN_1400983f0(local_b8);
  local_c8 = 0;
  local_c0 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_d8,false,0);
  FUN_140004e60(&local_d8,"shadowColor",0xb);
  FUN_140019858(local_b8,0);
  piVar2 = (int *)FUN_14006a704(lVar1);
  if (*piVar2 == 0) {
    *piVar2 = 5;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018();
    }
  }
  *(int **)(param_1 + 0x148) = piVar2 + 4;
  FUN_1400983f0(local_b8);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_d8);
  local_c8 = 0;
  local_c0 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_d8,false,0);
  FUN_140004e60(&local_d8,"effectPower",0xb);
  FUN_14001989c(local_b8,0x41000000);
  piVar2 = (int *)FUN_14006a704(lVar1);
  if (*piVar2 == 0) {
    *piVar2 = 1;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018();
    }
  }
  *(int **)(param_1 + 0x128) = piVar2 + 4;
  FUN_1400983f0(local_b8);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_d8);
  local_c8 = 0;
  local_c0 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_d8,false,0);
  FUN_140004e60(&local_d8,"style",5);
  FUN_140019858(local_b8,0);
  piVar2 = (int *)FUN_14006a704(lVar1);
  if (*piVar2 == 0) {
    *piVar2 = 5;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018();
    }
  }
  *(int **)(param_1 + 0x120) = piVar2 + 4;
  FUN_1400983f0(local_b8);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_d8);
  local_c8 = 0;
  local_c0 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_d8,false,0);
  FUN_140004e60(&local_d8,&DAT_14032b2ac,4);
  lVar3 = FUN_14006a64c(lVar1,&local_d8);
  *(longlong *)(param_1 + 0x100) = lVar3 + 0x20;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_d8);
  local_d8 = FUN_14004d148;
  uStack_d0 = 0;
  local_c8 = param_1;
  FUN_14004d4dc(local_b8,&local_d8);
  local_108[0] = 1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_68,"text");
  uVar4 = FUN_14006a64c(lVar1,local_68);
  uVar4 = FUN_140098474(uVar4);
  local_118 = 0;
  FUN_14001515c(uVar4,local_100,local_108,local_b8);
  FUN_140082dac(local_100);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_68);
  FUN_140012d10(local_b8);
  FUN_140019858(local_b8,0);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_68,"font");
  piVar2 = (int *)FUN_14006a704(lVar1,local_68,local_b8);
  if (*piVar2 == 0) {
    *piVar2 = 5;
    piVar2[4] = 0;
    if (*(longlong *)(piVar2 + 0x10) != 0) {
      FUN_14000b018(*(longlong *)(piVar2 + 0x10),piVar2);
    }
  }
  *(int **)(param_1 + 0x118) = piVar2 + 4;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_68);
  FUN_1400983f0(local_b8);
  local_d8 = (code *)&LAB_14004d294;
  uStack_d0 = 0;
  local_c8 = param_1;
  FUN_14004d4dc(local_b8,&local_d8);
  local_108[0] = 1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_68,"font");
  uVar4 = FUN_14006a64c(lVar1,local_68);
  uVar4 = FUN_140098474(uVar4);
  local_118 = 0;
  FUN_14001515c(uVar4,local_100,local_108,local_b8);
  FUN_140082dac(local_100);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_68);
  FUN_140012d10(local_b8);
  local_d8 = (code *)&LAB_14004d284;
  uStack_d0 = 0;
  local_c8 = param_1;
  FUN_14004d4dc(local_b8,&local_d8);
  local_108[0] = 1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_68,"scale2d");
  uVar4 = FUN_14006a64c(*(longlong *)(param_1 + 0x40) + 0x88,local_68);
  uVar4 = FUN_140098474(uVar4);
  local_118 = 0;
  FUN_14001515c(uVar4,local_100,local_108,local_b8);
  FUN_140082dac(local_100);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_68);
  FUN_140012d10(local_b8);
  local_d8 = FUN_14004ce94;
  uStack_d0 = 0;
  local_c8 = param_1;
  FUN_14004d5cc(local_b8,&local_d8);
  local_108[0] = 1;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_68,"OnRender");
  uVar4 = FUN_14006a564(*(longlong *)(param_1 + 0x40) + 0x88,local_68);
  local_118 = 0;
  FUN_1400152b4(uVar4,local_100,local_108,local_b8);
  FUN_140082dac(local_100);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_68);
  FUN_140012d98(local_b8);
  return;
}
