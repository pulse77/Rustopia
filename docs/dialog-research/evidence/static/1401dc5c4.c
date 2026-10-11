/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1401dc5c4(longlong param_1)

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
  undefined1 auStack_238 [40];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_210;
  longlong local_208;
  longlong lStack_200;
  undefined8 local_1f8;
  undefined8 *local_1f0;
  undefined8 local_1e8;
  longlong local_1e0 [2];
  longlong *local_1d0 [2];
  undefined8 local_1c0;
  longlong local_1b8 [2];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_1a8;
  undefined7 uStack_1a7;
  ulonglong local_198;
  ulonglong local_190;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_188 [16];
  undefined8 local_178;
  undefined8 local_170;
  undefined8 local_168 [3];
  ulonglong local_150;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_148 [16];
  undefined8 local_138;
  undefined8 local_130;
  undefined1 local_128;
  undefined7 uStack_127;
  undefined8 local_118;
  ulonglong local_110;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_108 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_e8 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_c8 [16];
  undefined8 local_b8;
  undefined8 local_b0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_a8 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_88 [32];
  undefined1 local_68;
  undefined7 uStack_67;
  undefined8 local_58;
  ulonglong local_50;
  ulonglong local_48;
  
  local_1c0 = 0xfffffffffffffffe;
  local_48 = DAT_1403fff60 ^ (ulonglong)auStack_238;
  local_1f0 = (undefined8 *)0x0;
  local_1e8 = 0;
  local_1f0 = (undefined8 *)FUN_140038c3c(&local_1f0);
  local_b0 = 0xf;
  local_b8 = 0;
  local_c8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(local_c8,&DAT_14034fe8a,0);
  local_208 = 0;
  lStack_200 = 0;
  local_1f8 = 0;
  FUN_14001f544(param_1,&local_208);
  local_110 = 0xf;
  local_118 = 0;
  local_128 = 0;
  FUN_140004e60(&local_128,"returnName",10);
  param_1 = param_1 + 0x88;
  lVar3 = FUN_14006a64c(param_1,&local_128);
  uVar4 = FUN_14001fda8(&local_68,"action|dialog_return\ndialog_name|",lVar3 + 0x20);
  FUN_1400313b0(local_88,uVar4,&DAT_14035050c);
  if (0xf < local_50) {
    FUN_140004184(CONCAT71(uStack_67,local_68),local_50 + 1,1);
  }
  local_50 = 0xf;
  local_58 = 0;
  local_68 = 0;
  if (0xf < local_110) {
    FUN_140004184(CONCAT71(uStack_127,local_128),local_110 + 1,1);
  }
  local_110 = 0xf;
  local_118 = 0;
  local_128 = 0;
  local_190 = 0xf;
  local_198 = 0;
  local_1a8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_1a8,"embed_data",10);
  lVar3 = FUN_14006a64c(param_1,&local_1a8);
  FUN_1400149a8(local_88,lVar3 + 0x20,0,0xffffffffffffffff);
  if (0xf < local_190) {
    FUN_140004184(CONCAT71(uStack_1a7,local_1a8),local_190 + 1,1);
  }
  local_190 = 0xf;
  local_198 = 0;
  local_1a8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_1a8,"embed_data",10);
  lVar3 = FUN_14006a64c(param_1,&local_1a8);
  if (local_c8 != (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)(lVar3 + 0x20))
  {
    FUN_140004d38(local_c8,(basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                           (lVar3 + 0x20),0,0xffffffffffffffff);
  }
  if (0xf < local_190) {
    FUN_140004184(CONCAT71(uStack_1a7,local_1a8),local_190 + 1,1);
  }
  uVar8 = 0;
  if (lStack_200 - local_208 >> 3 != 0) {
    do {
      local_210 = &local_1a8;
      local_190 = 0xf;
      local_198 = 0;
      local_1a8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(&local_1a8,"input_string|",0xd);
      uVar4 = FUN_140020554(*(undefined8 *)(local_208 + uVar8 * 8),local_168);
      cVar1 = FUN_140093b0c(uVar4,&local_1a8);
      if (0xf < local_150) {
        FUN_140004184(local_168[0],local_150 + 1,1);
      }
      if (cVar1 == '\0') {
        local_210 = local_188;
        local_170 = 0xf;
        local_178 = 0;
        local_188[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        FUN_140004e60(local_188,"input_checkbox|");
        uVar4 = FUN_140020554(*(undefined8 *)(local_208 + uVar8 * 8),local_e8);
        cVar1 = FUN_140093b0c(uVar4);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_e8);
        if (cVar1 != '\0') {
          uVar4 = FUN_140020554(*(undefined8 *)(local_208 + uVar8 * 8),local_e8);
          FUN_1400921a8(local_168,uVar4,1,0x7c);
          uVar2 = FUN_140023060(*(undefined8 *)(local_208 + uVar8 * 8));
          uVar4 = FUN_1401ddacc(local_148,uVar2);
          uVar6 = FUN_140031458(local_188,local_168,&DAT_1403505cc);
          uVar4 = FUN_14006b57c(local_a8,uVar6,uVar4);
          uVar4 = FUN_1400313b0(local_108,uVar4,&DAT_140350584);
          FUN_1400149a8(local_88,uVar4,0,0xffffffffffffffff);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_108);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_a8);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_188);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_148);
          if (DAT_14040b458 < 150.813) {
            DAT_14040b454 = DAT_14040b454 - DAT_14040b450;
          }
          uVar2 = FUN_140023060(*(undefined8 *)(local_208 + uVar8 * 8));
          FUN_1401ddacc(local_108,uVar2);
          FUN_1401dd9b8(&local_1f0,local_1d0);
          FID_conflict_operator_(local_1d0[0] + 8);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_108);
          goto LAB_1401dcbd0;
        }
      }
      else {
        uVar4 = FUN_140020554(*(undefined8 *)(local_208 + uVar8 * 8),local_a8);
        FUN_1400921a8(local_168,uVar4,1,0x7c);
        local_170 = 0xf;
        local_178 = 0;
        local_188[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        FUN_140004e60(local_188,&DAT_140350f78,4);
        local_130 = 0xf;
        local_138 = 0;
        local_148[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        FUN_140004e60(local_148,"InputTextRender",0xf);
        lVar3 = FUN_14001e44c(*(undefined8 *)(local_208 + uVar8 * 8),local_148,0);
        lVar3 = FUN_14006a64c(lVar3 + 0x48,local_188);
        local_190 = 0xf;
        local_198 = 0;
        local_1a8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        FUN_140004d38(&local_1a8,lVar3 + 0x20,0,0xffffffffffffffff);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_148);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_188);
        DAT_14040b454 = DAT_14040b454 + 0x5c;
        if (local_198 != 0) {
          pbVar9 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                   CONCAT71(uStack_1a7,local_1a8);
          uVar7 = local_190;
          uVar10 = 0;
          uVar11 = local_198;
          do {
            pbVar5 = &local_1a8;
            if (0xf < uVar7) {
              pbVar5 = pbVar9;
            }
            if (pbVar5[uVar10] ==
                (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x7c) {
              pbVar5 = &local_1a8;
              if (0xf < uVar7) {
                pbVar5 = pbVar9;
              }
              pbVar5[uVar10] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x5b
              ;
              pbVar9 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                       CONCAT71(uStack_1a7,local_1a8);
              uVar7 = local_190;
              uVar11 = local_198;
            }
            uVar10 = (ulonglong)((int)uVar10 + 1);
          } while (uVar10 < uVar11);
        }
        uVar4 = FUN_140031458(local_e8,local_168,&DAT_140350574);
        uVar4 = FUN_140056bb0(local_108,uVar4,&local_1a8);
        uVar4 = FUN_1400313b0(local_a8,uVar4,&DAT_14035054c);
        FUN_1400149a8(local_88,uVar4,0,0xffffffffffffffff);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_a8);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_108);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_e8);
        FUN_1401dd9b8(&local_1f0);
        if ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)(local_1e0[0] + 0x40)
            != &local_1a8) {
          FUN_140004d38();
        }
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_1a8);
LAB_1401dcbd0:
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_168);
      }
      local_210 = local_188;
      local_178 = 0;
      local_170 = 0;
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_188,false,0)
      ;
      FUN_140004e60(local_188,"input_checkicon|",0x10);
      uVar4 = FUN_140020554(*(undefined8 *)(local_208 + uVar8 * 8),local_e8);
      cVar1 = FUN_140093b0c(uVar4,local_188);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_e8);
      if (cVar1 != '\0') {
        uVar4 = FUN_140020554(*(undefined8 *)(local_208 + uVar8 * 8),local_e8);
        FUN_1400921a8(local_168,uVar4,1,0x7c);
        DAT_14040b454 = DAT_14040b454 + 1;
        uVar2 = FUN_140023060(*(undefined8 *)(local_208 + uVar8 * 8));
        uVar4 = FUN_1401ddacc(local_148,uVar2);
        uVar6 = FUN_140031458(local_188,local_168,&DAT_140350604);
        uVar4 = FUN_14006b57c(local_a8,uVar6,uVar4);
        uVar4 = FUN_1400313b0(local_108,uVar4,&DAT_1403505ec);
        FUN_1400149a8(local_88,uVar4,0,0xffffffffffffffff);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_108);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_a8);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_188);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_148);
        uVar2 = FUN_140023060(*(undefined8 *)(local_208 + uVar8 * 8));
        uVar4 = FUN_1401ddacc(local_108,uVar2);
        FUN_1401dd9b8(&local_1f0,local_1b8,local_168);
        FID_conflict_operator_(local_1b8[0] + 0x40,uVar4);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_108);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_168);
      }
      uVar8 = (ulonglong)((int)uVar8 + 1);
    } while (uVar8 < (ulonglong)(lStack_200 - local_208 >> 3));
  }
  FUN_1400a6e18();
  FUN_14028503c(2,local_88);
  local_210 = local_188;
  local_1d0[0] = local_1e0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_168,
             "returnName");
  local_178 = 0;
  local_170 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_188,false,0);
  FUN_140004d38(local_188,local_c8,0,0xffffffffffffffff);
  FUN_1401dcedc(local_1e0,&local_1f0);
  lVar3 = FUN_14006a64c(param_1);
  local_138 = 0;
  local_130 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_148,false,0);
  FUN_140004d38(local_148,lVar3 + 0x20,0,0xffffffffffffffff);
  FUN_1401e3714(local_148,local_1e0,local_188);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
            ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)local_168);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_88);
  FUN_1401bc8d0(&local_208);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_c8);
  FUN_140038dd0(&local_1f0,local_1e0,*local_1f0,local_1f0);
  FUN_140004184(local_1f0,1,0x60);
  return;
}
