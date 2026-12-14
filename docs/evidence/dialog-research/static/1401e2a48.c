/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1401e2a48(longlong param_1,char param_2,char param_3)

{
  ulonglong *puVar1;
  bool bVar2;
  bool bVar3;
  bool bVar4;
  bool bVar5;
  bool bVar6;
  char cVar7;
  int iVar8;
  uint uVar9;
  undefined4 uVar10;
  longlong lVar11;
  undefined8 uVar12;
  longlong lVar13;
  undefined4 *puVar14;
  longlong *plVar15;
  undefined8 *puVar16;
  size_t sVar17;
  undefined1 auStack_108 [32];
  undefined8 local_e8;
  uint local_e0;
  undefined4 local_d8 [2];
  undefined4 local_d0;
  undefined4 local_cc;
  undefined8 local_c0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_b8;
  undefined7 uStack_b7;
  undefined8 local_a8;
  ulonglong local_a0;
  undefined1 local_98;
  undefined7 uStack_97;
  undefined8 local_88;
  ulonglong local_80;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_78;
  undefined7 uStack_77;
  undefined8 local_68;
  ulonglong local_60;
  undefined1 local_58;
  undefined7 uStack_57;
  undefined8 local_48;
  ulonglong local_40;
  ulonglong local_38;
  
  local_c0 = 0xfffffffffffffffe;
  local_38 = DAT_1403fff60 ^ (ulonglong)auStack_108;
  local_d8[0] = 0;
  lVar11 = FUN_1400a2050();
  if (lVar11 == 0) {
    return;
  }
  lVar11 = FUN_1400a2050();
  bVar4 = false;
  if (*(char *)(lVar11 + 0x2da) == '\0') {
    return;
  }
  lVar11 = FUN_140008a50();
  if (lVar11 == 0) {
    return;
  }
  local_80 = 0xf;
  local_88 = 0;
  local_98 = 0;
  FUN_140004e60(&local_98,"ItemPick");
  uVar12 = FUN_140008a50();
  lVar11 = FUN_14001dc6c(uVar12,&local_98);
  if (0xf < local_80) {
    FUN_140004184(CONCAT71(uStack_97,local_98),local_80 + 1);
  }
  local_80 = 0xf;
  local_88 = 0;
  local_98 = 0;
  if (lVar11 != 0) {
    FUN_140201ae8(lVar11);
  }
  if (param_1 == 0) {
    local_80 = 0xf;
    local_88 = 0;
    local_98 = 0;
    FUN_140004e60(&local_98,"GenericDialog",0xd);
    uVar12 = FUN_140008a50();
    lVar11 = FUN_14001dc6c(uVar12,&local_98);
    if (0xf < local_80) {
      FUN_140004184(CONCAT71(uStack_97,local_98),local_80 + 1,1);
    }
    local_80 = 0xf;
    local_88 = 0;
    local_98 = 0;
    DAT_14040b494 = DAT_14040b494 + 0x22;
    if (lVar11 == 0) {
      return;
    }
    local_40 = 0xf;
    local_48 = 0;
    local_58 = 0;
    FUN_140004e60(&local_58,"scroll_child");
    param_1 = FUN_14001dc6c(lVar11,&local_58);
    if (0xf < local_40) {
      FUN_140004184(CONCAT71(uStack_57,local_58));
    }
    local_40 = 0xf;
    local_48 = 0;
    local_58 = 0;
    DAT_14040b498 = DAT_14040b498 + 9.0;
    if (param_1 == 0) goto LAB_1401e2ff8;
  }
  DAT_14040b494 = DAT_14040b494 - ((int)DAT_14040b490 + (int)DAT_14040b498);
  if (param_3 != '\0') {
    local_a0 = 0xf;
    local_a8 = 0;
    local_b8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_b8,"returnName",10);
    local_d8[0] = 1;
    lVar11 = param_1 + 0x88;
    lVar13 = FUN_14006a64c(lVar11,&local_b8);
    puVar16 = (undefined8 *)(lVar13 + 0x20);
    puVar1 = (ulonglong *)(lVar13 + 0x30);
    if (0xf < *(ulonglong *)(lVar13 + 0x38)) {
      puVar16 = (undefined8 *)*puVar16;
    }
    sVar17 = 10;
    if (*puVar1 < 10) {
      sVar17 = *puVar1;
    }
    if (((sVar17 == 0) || (iVar8 = memcmp(puVar16,"crime_edit",sVar17), iVar8 == 0)) &&
       (bVar5 = false, bVar6 = false, *puVar1 == 10)) {
LAB_1401e2db3:
      bVar3 = bVar6;
      bVar2 = bVar5;
      bVar4 = true;
    }
    else {
      local_60 = 0xf;
      local_68 = 0;
      local_78 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(&local_78,"returnName",10);
      local_d8[0] = 3;
      lVar13 = FUN_14006a64c(lVar11,&local_78);
      puVar16 = (undefined8 *)(lVar13 + 0x20);
      puVar1 = (ulonglong *)(lVar13 + 0x30);
      if (0xf < *(ulonglong *)(lVar13 + 0x38)) {
        puVar16 = (undefined8 *)*puVar16;
      }
      sVar17 = 7;
      if (*puVar1 < 7) {
        sVar17 = *puVar1;
      }
      if (((sVar17 == 0) || (iVar8 = memcmp(puVar16,"prezgob",sVar17), iVar8 == 0)) &&
         (bVar5 = false, bVar6 = true, *puVar1 == 7)) goto LAB_1401e2db3;
      local_80 = 0xf;
      local_88 = 0;
      local_98 = 0;
      FUN_140004e60(&local_98,"returnName",10);
      bVar3 = true;
      bVar2 = true;
      local_d8[0] = 7;
      lVar11 = FUN_14006a64c(lVar11,&local_98);
      puVar16 = (undefined8 *)(lVar11 + 0x20);
      puVar1 = (ulonglong *)(lVar11 + 0x30);
      if (0xf < *(ulonglong *)(lVar11 + 0x38)) {
        puVar16 = (undefined8 *)*puVar16;
      }
      sVar17 = 7;
      if (*puVar1 < 7) {
        sVar17 = *puVar1;
      }
      if (((sVar17 == 0) || (iVar8 = memcmp(puVar16,"surgery",sVar17), iVar8 == 0)) &&
         (bVar5 = true, bVar6 = true, *puVar1 == 7)) goto LAB_1401e2db3;
    }
    if (bVar2) {
      if (0xf < local_80) {
        FUN_140004184(CONCAT71(uStack_97,local_98),local_80 + 1);
      }
      local_80 = 0xf;
      local_88 = 0;
      local_98 = 0;
    }
    if (bVar3) {
      if (0xf < local_60) {
        FUN_140004184(CONCAT71(uStack_77,local_78),local_60 + 1);
      }
      local_60 = 0xf;
      local_68 = 0;
      local_78 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    }
    if (0xf < local_a0) {
      FUN_140004184(CONCAT71(uStack_b7,local_b8),local_a0 + 1);
    }
    if (bVar4) {
      FUN_1401e82e8(param_1);
    }
  }
  lVar11 = *(longlong *)(param_1 + 0x118);
  if (((lVar11 != 0) && (*(longlong *)(lVar11 + 0x118) != 0)) &&
     (lVar11 = *(longlong *)(*(longlong *)(lVar11 + 0x118) + 0x118), lVar11 != 0)) {
    local_a0 = 0xf;
    local_a8 = 0;
    local_b8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_b8,"PlayerPick",10);
    FUN_1400068b8();
    uVar12 = FUN_14001dc6c(lVar11,&local_b8);
    FUN_140026198(uVar12,0);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_b8);
  }
  FUN_1400239c8(param_1);
  DAT_14040b498 = DAT_14040b498 + 141697.0;
  if ((*(longlong *)(param_1 + 0x118) != 0) &&
     (lVar11 = *(longlong *)(*(longlong *)(param_1 + 0x118) + 0x118), lVar11 != 0)) {
    local_a0 = 0xf;
    local_a8 = 0;
    local_b8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_b8,"GenericDialogClosing",0x14);
    FUN_14001da1c(lVar11,&local_b8);
    puVar14 = (undefined4 *)FUN_14002f180(local_d8,lVar11);
    local_d0 = *puVar14;
    local_cc = 0x41a80000;
    local_e8._0_4_ = 0;
    FUN_140027798(lVar11,&local_d0,500,3);
    puVar14 = (undefined4 *)FUN_14002f180(local_d8,*(undefined8 *)(param_1 + 0x118));
    local_d0 = *puVar14;
    local_cc = 0x41a80000;
    local_e8 = (ulonglong)local_e8._4_4_ << 0x20;
    FUN_140027798(*(undefined8 *)(param_1 + 0x118),&local_d0,0x1c2,3);
    local_a0 = 0xf;
    local_a8 = 0;
    local_b8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_b8,"OnDelete",8);
    uVar9 = FUN_1400068b8();
    uVar12 = FUN_1400a2098();
    local_e8 = 0;
    local_e0 = uVar9;
    FUN_14006791c(uVar12,lVar11,500,&local_b8);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_b8);
  }
LAB_1401e2ff8:
  lVar11 = FUN_1400a20b8();
  if (lVar11 != 0) {
    plVar15 = (longlong *)FUN_1400a20b8();
    local_a0 = 0xf;
    local_a8 = 0;
    local_b8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_b8,"audio/dialog_close.wav");
    local_e0 = local_e0 & 0xffffff00;
    local_e8 = CONCAT71(local_e8._1_7_,1);
    (**(code **)(*plVar15 + 0x18))(plVar15,&local_b8,0,0);
  }
  uVar12 = FUN_1400a6e70();
  lVar11 = FUN_1401a9618(uVar12);
  if (lVar11 != 0) {
    uVar12 = FUN_1400a6e70();
    uVar12 = FUN_1401a9618(uVar12);
    FUN_1402467d4(uVar12);
  }
  if ((param_2 != '\0') && (lVar11 = FUN_1400a20b8(), lVar11 != 0)) {
    plVar15 = (longlong *)FUN_1400a20b8();
    local_a8 = 0;
    local_a0 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_b8,false,0);
    FUN_140004e60(&local_b8,"audio/dialog_cancel.wav");
    local_e0 = local_e0 & 0xffffff00;
    local_e8 = CONCAT71(local_e8._1_7_,1);
    (**(code **)(*plVar15 + 0x18))(plVar15,&local_b8,0,0);
  }
  FUN_1401feeec(0);
  local_a8 = 0;
  local_a0 = 0;
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_b8,false,0);
  FUN_140004e60(&local_b8,"WorldSelectMenu");
  uVar12 = FUN_140008a50();
  lVar11 = FUN_14001dc6c(uVar12,&local_b8);
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_b8);
  if (lVar11 != 0) {
    uVar10 = FUN_1400068b8();
    FUN_140023d4c(lVar11,1,0,uVar10);
    DAT_14040b498 = DAT_14040b498 + 240519.0;
    local_68 = 0;
    local_60 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_78,false,0);
    FUN_140004e60(&local_78,"WorldFader",10);
    lVar11 = FUN_14001dc6c(lVar11,&local_78);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_78);
    if (lVar11 != 0) {
      uVar10 = FUN_1400068b8();
      local_e8 = CONCAT44(local_e8._4_4_,uVar10);
      FUN_140025ea8(lVar11,0,400);
    }
    uVar12 = *(undefined8 *)(lVar11 + 0x118);
    FUN_1400068b8();
    FUN_140026198(uVar12,900);
    lVar11 = FUN_1400a6e18();
    FUN_1401ff23c(CONCAT71((int7)((ulonglong)*(longlong *)(lVar11 + 0x1010) >> 8),
                           *(undefined1 *)(*(longlong *)(lVar11 + 0x1010) + 0x125)),1);
  }
  lVar11 = FUN_1400a6e70();
  iVar8 = DAT_14040b494;
  if (*(longlong *)(lVar11 + 0x128) != 0) {
    uVar12 = FUN_1401b58e4(*(longlong *)(lVar11 + 0x128),&local_b8);
    cVar7 = FUN_1401f34a4(uVar12);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_b8);
    iVar8 = DAT_14040b494;
    if (cVar7 != '\0') {
      local_a8 = 0;
      local_a0 = 0;
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_b8,false,0)
      ;
      FUN_140004e60(&local_b8,&DAT_140353d4c,4);
      lVar11 = FUN_1400a6e18();
      lVar11 = FUN_14001dc6c(lVar11 + 0x908,&local_b8);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_b8);
      iVar8 = DAT_14040b494 + 0x4c;
      if (lVar11 == 0) {
        DAT_14040b494 = DAT_14040b494 + 0x4d;
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  (&local_b8,"WorldSpecificGUI");
        uVar12 = FUN_140008a50();
        lVar11 = FUN_14001dc6c(uVar12,&local_b8);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_b8);
        iVar8 = DAT_14040b494;
        if (lVar11 != 0) {
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_78,"GameMenu");
          lVar11 = FUN_14001dc6c(lVar11,&local_78);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_78);
          iVar8 = DAT_14040b494;
          if (lVar11 != 0) {
            FUN_1401e0f60(lVar11);
            iVar8 = DAT_14040b494;
          }
        }
      }
    }
  }
  DAT_14040b494 = iVar8;
  return;
}
