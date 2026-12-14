/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1401ac03c(longlong param_1,longlong param_2)

{
  char cVar1;
  longlong lVar2;
  longlong lVar3;
  longlong lVar4;
  longlong *plVar5;
  undefined1 auStack_158 [32];
  undefined1 local_138;
  undefined4 local_128 [2];
  undefined4 local_120;
  undefined4 local_11c;
  undefined8 local_118;
  int local_108;
  int local_104;
  int local_100;
  undefined4 local_fc;
  undefined4 local_f8 [2];
  undefined8 local_f0;
  undefined8 uStack_e8;
  undefined1 local_e0 [16];
  undefined8 local_d0;
  undefined8 local_c8;
  undefined8 local_c0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_b8 [16];
  undefined8 local_a8;
  undefined8 local_a0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_98 [16];
  undefined8 local_88;
  undefined8 local_80;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_78 [16];
  undefined8 local_68;
  undefined8 local_60;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_58 [16];
  undefined8 local_48;
  undefined8 local_40;
  ulonglong local_38;
  
  local_c0 = 0xfffffffffffffffe;
  local_38 = DAT_1403fff60 ^ (ulonglong)auStack_158;
  lVar4 = 0;
  if (*(longlong *)(param_1 + 0x128) == 0) {
    FUN_1400999a8("World doesn\'t exit, not spawning");
  }
  else {
    plVar5 = (longlong *)(param_2 + 0x20);
    if (0xf < *(ulonglong *)(param_2 + 0x38)) {
      plVar5 = (longlong *)*plVar5;
    }
    local_40 = 0xf;
    local_48 = 0;
    local_58[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    DAT_14040b380 = DAT_14040b380 + 4.0;
    local_138 = 0;
    FUN_140285424(plVar5,"spawn|",local_58,1);
    local_60 = 0xf;
    local_68 = 0;
    local_78[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    local_138 = 0;
    FUN_140285424(plVar5,"type|",local_78,1);
    local_120 = 0;
    local_11c = 0;
    FUN_14028596c(plVar5,"posXY|",&local_120);
    cVar1 = FUN_140285104(plVar5,"netID|",&local_fc);
    if (cVar1 != '\0') {
      FUN_140285104(plVar5,"userID|",local_f8);
      local_80 = 0xf;
      local_88 = 0;
      local_98[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      DAT_14040b37c = DAT_14040b37c + 8;
      local_138 = 0;
      FUN_140285424(plVar5,"name|",local_98,1);
      local_a0 = 0xf;
      local_a8 = 0;
      local_b8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(local_b8,&DAT_14034a74c,2);
      local_138 = 0;
      FUN_140285424(plVar5,"country|",local_b8,1);
      local_108 = 0;
      cVar1 = FUN_140285104(plVar5,"invis|",&local_108);
      if (cVar1 != '\0') {
        local_100 = 0;
        cVar1 = FUN_140285104(plVar5,"mstate|",&local_100);
        if (cVar1 != '\0') {
          local_104 = 0;
          cVar1 = FUN_140285104(plVar5,"smstate|",&local_104);
          if (cVar1 == '\0') {
            DAT_14040b37c = DAT_14040b37c + 0x5a;
          }
          else {
            local_f0 = 0;
            uStack_e8 = 0;
            if (DAT_14040b380 < 103.497) {
              DAT_14040b37c = DAT_14040b37c - DAT_14040b378;
            }
            cVar1 = FUN_140285a80(plVar5,"colrect|",&local_f0);
            if (cVar1 == '\0') {
              if (DAT_14040b380 < 10.8932) {
                DAT_14040b37c = DAT_14040b37c - DAT_14040b378;
              }
            }
            else {
              cVar1 = FUN_1401b4fbc(local_58,"avatar");
              if (cVar1 != '\0') {
                DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
                local_118 = operator_new(0x1ca0);
                lVar2 = lVar4;
                if (local_118 != (void *)0x0) {
                  lVar2 = FUN_14023cfa4(local_118);
                }
                DAT_14040b37c = DAT_14040b37c + 0x2b;
                local_118 = operator_new(0x30);
                lVar3 = lVar4;
                if (local_118 != (void *)0x0) {
                  lVar3 = FUN_14025ca10(local_118);
                }
                if (local_108 != 0) {
                  FUN_14024675c(lVar2,1);
                }
                FUN_140243a94(lVar2,local_100 != 0,local_104 != 0);
                FUN_14023fcd4(lVar2,lVar3);
                FUN_140254874(lVar2,local_fc);
                local_c8 = 0xf;
                local_d0 = 0;
                local_e0[0] = 0;
                FUN_140004d38(local_e0,local_98,0,0xffffffffffffffff);
                FUN_1401b59a8(lVar2,local_e0);
                local_c8 = 0xf;
                local_d0 = 0;
                local_e0[0] = 0;
                FUN_140004d38(local_e0,local_b8,0,0xffffffffffffffff);
                FUN_1402463cc(lVar2,local_e0);
                *(undefined4 *)(lVar2 + 0x1e4) = local_f8[0];
                cVar1 = FUN_140285104(plVar5,"battle|",local_128);
                if (cVar1 == '\0') {
                  *(undefined2 *)(lVar2 + 0x31d) = 0xffff;
                }
                else {
                  DAT_14040b380 = DAT_14040b380 + 247001.0;
                  *(undefined1 *)(lVar2 + 0x31d) = (undefined1)local_128[0];
                  cVar1 = FUN_140285104(plVar5,"bflag|",local_128);
                  if (cVar1 == '\0') {
                    local_128[0]._0_1_ = 0xff;
                  }
                  *(undefined1 *)(lVar2 + 0x31e) = (undefined1)local_128[0];
                  local_128[0] = 0;
                  FUN_140285104(plVar5,"bscore|",local_128);
                  FUN_140246f48(lVar2,local_128[0]);
                }
                cVar1 = FUN_1401b4fbc(local_78,"local");
                if (cVar1 == '\0') {
                  local_118 = operator_new(200);
                  if (local_118 != (void *)0x0) {
                    lVar4 = FUN_14023c09c(local_118);
                  }
                  FUN_140243ac0(lVar2,lVar4);
                }
                else {
                  *(undefined8 *)(param_1 + 0x22c) = 0;
                  DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
                  local_118 = operator_new(0x30);
                  lVar3 = lVar4;
                  if (local_118 != (void *)0x0) {
                    lVar3 = FUN_140254a5c(local_118);
                  }
                  FUN_140240eb0(lVar2,lVar3);
                  local_118 = operator_new(0x90);
                  if (local_118 != (void *)0x0) {
                    lVar4 = FUN_14023ca28(local_118);
                  }
                  FUN_140243ad4(lVar2,lVar4);
                  *(longlong *)(param_1 + 0x180) = lVar2;
                  local_118 = (void *)CONCAT44(local_11c,local_120);
                  lVar4 = FUN_14029f384(*(longlong *)(param_1 + 0x128) + 0x10,&local_118);
                  if (lVar4 != 0) {
                    *(uint *)(*(longlong *)(param_1 + 0x180) + 0x304) =
                         (uint)*(ushort *)(lVar4 + 0xc);
                  }
                }
                lVar4 = FUN_1400a6e70();
                FUN_1402563c4(lVar4 + 0x148,lVar2);
                FUN_140255c50(lVar2,(float)uStack_e8 - (float)local_f0,
                              uStack_e8._4_4_ - local_f0._4_4_);
                *(undefined4 *)(lVar2 + 8) = local_120;
                *(undefined4 *)(lVar2 + 0xc) = local_11c;
                DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
                FUN_140254880(lVar2);
                DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
              }
            }
          }
        }
      }
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_b8);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_98);
    }
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_78);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_58);
  }
  return;
}
