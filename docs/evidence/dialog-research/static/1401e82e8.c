/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1401e82e8(longlong param_1)

{
  char cVar1;
  undefined1 uVar2;
  longlong lVar3;
  undefined8 uVar4;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *pbVar5;
  undefined8 uVar6;
  ulonglong uVar7;
  ulonglong uVar8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *pbVar9;
  ulonglong uVar10;
  ulonglong uVar11;
  undefined1 auStack_228 [40];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_200;
  longlong local_1f8;
  longlong lStack_1f0;
  undefined8 local_1e8;
  undefined8 *local_1e0;
  undefined8 local_1d8;
  longlong local_1d0 [2];
  longlong *local_1c0 [2];
  undefined8 local_1b0;
  longlong local_1a8 [2];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_198;
  undefined7 uStack_197;
  ulonglong local_188;
  ulonglong local_180;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_178 [16];
  undefined8 local_168;
  undefined8 local_160;
  undefined8 local_158 [3];
  ulonglong local_140;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_138 [16];
  undefined8 local_128;
  undefined8 local_120;
  undefined1 local_118;
  undefined7 uStack_117;
  undefined8 local_108;
  ulonglong local_100;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_f8 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_d8 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_b8 [16];
  undefined8 local_a8;
  undefined8 local_a0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_98 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_78 [32];
  undefined1 local_58;
  undefined7 uStack_57;
  undefined8 local_48;
  ulonglong local_40;
  ulonglong local_38;
  
  local_1b0 = 0xfffffffffffffffe;
  local_38 = DAT_1403fff60 ^ (ulonglong)auStack_228;
  local_1e0 = (undefined8 *)0x0;
  local_1d8 = 0;
  local_1e0 = (undefined8 *)FUN_140038c3c(&local_1e0);
  if (DAT_14040b498 < 64.2826) {
    DAT_14040b494 = DAT_14040b494 - DAT_14040b490;
  }
  local_a0 = 0xf;
  local_a8 = 0;
  local_b8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_b8,&DAT_140352c21,0);
  local_1f8 = 0;
  lStack_1f0 = 0;
  local_1e8 = 0;
  FUN_14001f544(param_1,&local_1f8);
  local_100 = 0xf;
  local_108 = 0;
  local_118 = 0;
  FUN_140004e60(&local_118,"returnName",10);
  param_1 = param_1 + 0x88;
  lVar3 = FUN_14006a64c(param_1,&local_118);
  uVar4 = FUN_14001fda8(&local_58,"action|dialog_return\ndialog_name|",lVar3 + 0x20);
  FUN_1400313b0(local_78,uVar4,&DAT_140352d44);
  if (0xf < local_40) {
    FUN_140004184(CONCAT71(uStack_57,local_58),local_40 + 1,1);
  }
  local_40 = 0xf;
  local_48 = 0;
  local_58 = 0;
  if (0xf < local_100) {
    FUN_140004184(CONCAT71(uStack_117,local_118),local_100 + 1,1);
  }
  local_100 = 0xf;
  local_108 = 0;
  local_118 = 0;
  local_180 = 0xf;
  local_188 = 0;
  local_198 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_198,"embed_data",10);
  lVar3 = FUN_14006a64c(param_1,&local_198);
  FUN_1400149a8(local_78,lVar3 + 0x20,0,0xffffffffffffffff);
  if (0xf < local_180) {
    FUN_140004184(CONCAT71(uStack_197,local_198),local_180 + 1,1);
  }
  DAT_14040b494 = DAT_14040b494 + 1;
  local_180 = 0xf;
  local_188 = 0;
  local_198 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_198,"embed_data",10);
  lVar3 = FUN_14006a64c(param_1,&local_198);
  if (local_b8 != (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)(lVar3 + 0x20))
  {
    FUN_140004d38(local_b8,(basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                           (lVar3 + 0x20),0,0xffffffffffffffff);
  }
  if (0xf < local_180) {
    FUN_140004184(CONCAT71(uStack_197,local_198),local_180 + 1,1);
  }
  uVar8 = 0;
  if (lStack_1f0 - local_1f8 >> 3 != 0) {
    do {
      local_200 = &local_198;
      local_180 = 0xf;
      local_188 = 0;
      local_198 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(&local_198,"input_string|",0xd);
      uVar4 = FUN_140020554(*(undefined8 *)(local_1f8 + uVar8 * 8),local_158);
      cVar1 = FUN_140093b0c(uVar4,&local_198);
      if (0xf < local_140) {
        FUN_140004184(local_158[0],local_140 + 1,1);
      }
      if (cVar1 == '\0') {
        local_200 = local_178;
        local_160 = 0xf;
        local_168 = 0;
        local_178[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        FUN_140004e60(local_178,"input_checkbox|");
        uVar4 = FUN_140020554(*(undefined8 *)(local_1f8 + uVar8 * 8),local_d8);
        cVar1 = FUN_140093b0c(uVar4);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_d8);
        if (cVar1 != '\0') {
          DAT_14040b494 = DAT_14040b494 + 0xb;
          uVar4 = FUN_140020554(*(undefined8 *)(local_1f8 + uVar8 * 8),local_d8);
          FUN_1400921a8(local_158,uVar4,1,0x7c);
          uVar2 = FUN_140023060(*(undefined8 *)(local_1f8 + uVar8 * 8));
          uVar4 = FUN_1401ddacc(local_138,uVar2);
          uVar6 = FUN_140031458(local_178,local_158,&DAT_140352dbc);
          uVar4 = FUN_14006b57c(local_98,uVar6,uVar4);
          uVar4 = FUN_1400313b0(local_f8,uVar4,&DAT_140352d9c);
          FUN_1400149a8(local_78,uVar4,0,0xffffffffffffffff);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_f8);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_98);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_178);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_138);
          uVar2 = FUN_140023060(*(undefined8 *)(local_1f8 + uVar8 * 8));
          FUN_1401ddacc(local_f8,uVar2);
          FUN_1401dd9b8(&local_1e0,local_1c0);
          FID_conflict_operator_(local_1c0[0] + 8);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_f8);
          goto LAB_1401e88fb;
        }
      }
      else {
        uVar4 = FUN_140020554(*(undefined8 *)(local_1f8 + uVar8 * 8),local_98);
        FUN_1400921a8(local_158,uVar4,1,0x7c);
        local_160 = 0xf;
        local_168 = 0;
        local_178[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        FUN_140004e60(local_178,&DAT_140352e98,4);
        local_120 = 0xf;
        local_128 = 0;
        local_138[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        FUN_140004e60(local_138,"InputTextRender",0xf);
        lVar3 = FUN_14001e44c(*(undefined8 *)(local_1f8 + uVar8 * 8),local_138,0);
        lVar3 = FUN_14006a64c(lVar3 + 0x48,local_178);
        local_180 = 0xf;
        local_188 = 0;
        local_198 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        FUN_140004d38(&local_198,lVar3 + 0x20,0,0xffffffffffffffff);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_138);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_178);
        if (local_188 != 0) {
          pbVar9 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                   CONCAT71(uStack_197,local_198);
          uVar7 = local_180;
          uVar10 = 0;
          uVar11 = local_188;
          do {
            pbVar5 = &local_198;
            if (0xf < uVar7) {
              pbVar5 = pbVar9;
            }
            if (pbVar5[uVar10] ==
                (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x7c) {
              pbVar5 = &local_198;
              if (0xf < uVar7) {
                pbVar5 = pbVar9;
              }
              pbVar5[uVar10] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x5b
              ;
              pbVar9 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                       CONCAT71(uStack_197,local_198);
              uVar7 = local_180;
              uVar11 = local_188;
            }
            uVar10 = (ulonglong)((int)uVar10 + 1);
          } while (uVar10 < uVar11);
        }
        uVar4 = FUN_140031458(local_d8,local_158,&DAT_140352d7c);
        uVar4 = FUN_140056bb0(local_f8,uVar4,&local_198);
        uVar4 = FUN_1400313b0(local_98,uVar4,&DAT_140352d64);
        FUN_1400149a8(local_78,uVar4,0,0xffffffffffffffff);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_98);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_f8);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_d8);
        FUN_1401dd9b8(&local_1e0);
        if ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)(local_1d0[0] + 0x40)
            != &local_198) {
          FUN_140004d38((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                        (local_1d0[0] + 0x40),&local_198,0,0xffffffffffffffff);
        }
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_198);
LAB_1401e88fb:
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_158);
      }
      local_200 = local_178;
      local_168 = 0;
      local_160 = 0;
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_178,false,0)
      ;
      FUN_140004e60(local_178,"input_checkicon|",0x10);
      uVar4 = FUN_140020554(*(undefined8 *)(local_1f8 + uVar8 * 8),local_d8);
      cVar1 = FUN_140093b0c(uVar4,local_178);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_d8);
      if (cVar1 != '\0') {
        uVar4 = FUN_140020554(*(undefined8 *)(local_1f8 + uVar8 * 8),local_d8);
        FUN_1400921a8(local_158,uVar4,1,0x7c);
        uVar2 = FUN_140023060(*(undefined8 *)(local_1f8 + uVar8 * 8));
        uVar4 = FUN_1401ddacc(local_138,uVar2);
        uVar6 = FUN_140031458(local_178,local_158,&DAT_140352e24);
        uVar4 = FUN_14006b57c(local_98,uVar6,uVar4);
        uVar4 = FUN_1400313b0(local_f8,uVar4,&DAT_140352dec);
        FUN_1400149a8(local_78,uVar4,0,0xffffffffffffffff);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_f8);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_98);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_178);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_138);
        uVar2 = FUN_140023060(*(undefined8 *)(local_1f8 + uVar8 * 8));
        uVar4 = FUN_1401ddacc(local_f8,uVar2);
        FUN_1401dd9b8(&local_1e0,local_1a8,local_158);
        FID_conflict_operator_(local_1a8[0] + 0x40,uVar4);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_f8);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_158);
      }
      uVar8 = (ulonglong)((int)uVar8 + 1);
    } while (uVar8 < (ulonglong)(lStack_1f0 - local_1f8 >> 3));
  }
  FUN_1400a6e18();
  FUN_14028503c(2,local_78);
  local_200 = local_178;
  local_1c0[0] = local_1d0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_158,
             "returnName");
  local_168 = 0;
  local_160 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_178,false,0);
  FUN_140004d38(local_178,local_b8,0,0xffffffffffffffff);
  FUN_1401dcedc(local_1d0,&local_1e0);
  lVar3 = FUN_14006a64c(param_1);
  local_128 = 0;
  local_120 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_138,false,0);
  FUN_140004d38(local_138,lVar3 + 0x20,0,0xffffffffffffffff);
  FUN_1401e3714(local_138,local_1d0,local_178);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_158);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_78);
  FUN_1401bc8d0(&local_1f8);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_b8);
  FUN_140038dd0(&local_1e0,local_1d0,*local_1e0,local_1e0);
  FUN_140004184(local_1e0,1,0x60);
  return;
}
