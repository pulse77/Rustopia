/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14029404c(longlong param_1,longlong param_2,int *param_3,char param_4,longlong param_5,
                  char param_6,longlong param_7)

{
  uint *puVar1;
  byte bVar2;
  ushort uVar3;
  uint uVar4;
  longlong *plVar5;
  undefined1 uVar6;
  char cVar7;
  char cVar8;
  short sVar9;
  undefined2 uVar10;
  int iVar11;
  undefined4 uVar12;
  undefined8 uVar13;
  int *piVar14;
  longlong lVar15;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *pbVar16;
  undefined8 *puVar17;
  ulonglong uVar18;
  undefined1 auStack_f8 [32];
  char local_d8;
  longlong local_c8;
  undefined8 local_c0;
  undefined1 local_b8 [8];
  longlong local_b0;
  longlong *local_a8;
  longlong local_a0;
  undefined8 local_98;
  undefined2 local_90;
  undefined6 uStack_8e;
  short local_88;
  short local_82;
  longlong local_80;
  ulonglong local_78;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_70 [16];
  undefined8 local_60;
  undefined8 local_58;
  ulonglong local_50;
  
  local_98 = 0xfffffffffffffffe;
  local_50 = DAT_1403fff60 ^ (ulonglong)auStack_f8;
  local_c8 = param_7;
  local_58 = 0xf;
  local_60 = 0;
  local_70[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  local_a0 = param_1;
  FUN_1402979ec(param_1,0);
  if (param_6 == '\0') {
LAB_140294151:
    if (param_4 == '\0') goto LAB_140294162;
    *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(param_1 + 8);
  }
  else {
    if (param_4 != '\0') {
      bVar2 = *(byte *)(param_1 + 8);
      if (5 < bVar2) {
        if (bVar2 < 8) {
LAB_140294114:
          *(undefined1 *)(*param_3 + param_2) = 2;
          *param_3 = *param_3 + 1;
          FUN_140093cbc(param_1 + 0x30,param_2,param_3,param_4);
          *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0xc);
          *param_3 = *param_3 + 4;
          *(undefined4 *)(param_1 + 0x70) = 0;
          goto LAB_1402960fc;
        }
        if (0xb < bVar2) {
          if (bVar2 < 0xe) goto LAB_140294114;
          if (bVar2 == 0x40) {
            *(undefined1 *)(*param_3 + param_2) = 0x38;
            *param_3 = *param_3 + 1;
            FUN_140093cbc(param_1 + 0x30,param_2,param_3,param_4);
            *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0x7c);
            *param_3 = *param_3 + 4;
            goto LAB_1402960fc;
          }
        }
      }
      goto LAB_140294151;
    }
LAB_140294162:
    *(undefined1 *)(param_1 + 8) = *(undefined1 *)(*param_3 + param_2);
  }
  *param_3 = *param_3 + 1;
  if (0x4a < *(byte *)(param_1 + 8)) {
    FUN_1400999a8("Bad type of %d detected in tileextra",*(undefined1 *)(param_1 + 8));
  }
  lVar15 = local_c8;
  cVar8 = param_4;
  switch(*(undefined1 *)(param_1 + 8)) {
  case 1:
    if (param_6 == '\0') {
      if (local_c8 != 0) {
        uVar3 = *(ushort *)(local_c8 + 4);
        lVar15 = FUN_1400a20d8();
        cVar7 = FUN_14027def4((ulonglong)uVar3 * 0x378 + *(longlong *)(lVar15 + 8));
        if (cVar7 != '\0') {
          FUN_140004e60(param_1 + 0x30,&DAT_14036b33c,4);
          FUN_140004e60(param_1 + 0x10,&DAT_14036b307,0);
          FUN_140004e60(param_1 + 0x50,&DAT_14036b32d,0);
        }
      }
      FUN_140093cbc(param_1 + 0x10,param_2,param_3,param_4);
      FUN_140093cbc(param_1 + 0x30,param_2,param_3,param_4);
      lVar15 = param_1 + 0x50;
    }
    else if (param_4 == '\0') {
      lVar15 = param_1 + 0x30;
      cVar8 = '\0';
    }
    else if ((local_c8 == 0) ||
            ((sVar9 = FUN_140292ca0(local_c8), sVar9 != 0x692 &&
             (sVar9 = FUN_140292ca0(lVar15), sVar9 != 0x126e)))) {
      lVar15 = param_1 + 0x10;
      if (*(longlong *)(param_1 + 0x20) == 0) {
        local_78 = 0xf;
        local_80 = 0;
        local_90._0_1_ = 0;
        FUN_140004d38(&local_90,param_1 + 0x30,0,0xffffffffffffffff);
        local_b8[0] = 0x3a;
        lVar15 = FUN_14001a980(&local_90,local_b8,0,1);
        if (lVar15 != -1) {
          FUN_140004f60(&local_90,lVar15,local_80 - lVar15);
          FUN_140014ac4(&local_90,&DAT_14036b338,3);
        }
        FUN_140093cbc(&local_90,param_2,param_3,param_4);
        if (0xf < local_78) {
          FUN_140004184(CONCAT62(uStack_8e,CONCAT11(local_90._1_1_,(undefined1)local_90)),
                        local_78 + 1,1);
        }
        goto switchD_1402941bb_caseD_42;
      }
    }
    else {
      lVar15 = param_1 + 0x30;
    }
LAB_1402941f6:
    FUN_140093cbc(lVar15,param_2,param_3,cVar8);
  case 0x42:
switchD_1402941bb_caseD_42:
    if (param_4 != '\0') {
      uVar6 = *(undefined1 *)(param_1 + 9);
      goto LAB_14029420a;
    }
    *(undefined1 *)(param_1 + 9) = *(undefined1 *)(*param_3 + param_2);
    goto LAB_14029421c;
  case 2:
    if ((local_c8 == 0) || (cVar8 = FUN_14028efac(local_c8), cVar8 == '\0')) {
      FUN_140093cbc(param_1 + 0x30,param_2,param_3,param_4);
    }
    else {
      if ((param_6 == '\0') || (param_4 == '\0')) {
        pbVar16 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                  (param_1 + 0x50);
      }
      else {
        FUN_140004e60(local_70,&DAT_14036b32e,0);
        DAT_14050bdf0 = DAT_14050bdf0 + 1;
        pbVar16 = local_70;
      }
      FUN_140093cbc(pbVar16,param_2,param_3,param_4);
      DAT_14050bdf0 = DAT_14050bdf0 + 0x36;
    }
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0xc) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0xc);
    }
    *param_3 = *param_3 + 4;
    goto LAB_1402953ab;
  case 3:
    if (param_4 == '\0') {
      *(undefined1 *)(param_1 + 9) = *(undefined1 *)(*param_3 + param_2);
    }
    else {
      *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(param_1 + 9);
    }
    *param_3 = *param_3 + 1;
    FUN_140280e74(param_1 + 0xc,param_2,param_3,param_4);
    local_c0 = CONCAT44(local_c0._4_4_,
                        (int)(*(longlong *)(param_1 + 0xa0) - *(longlong *)(param_1 + 0x98) >> 2));
    FUN_140280e74(&local_c0,param_2,param_3,param_4);
    if (param_4 == '\0') {
      FUN_14006e54c((longlong *)(param_1 + 0x98),(longlong)(int)(uint)local_c0);
      DAT_14050bdf4 = DAT_14050bdf4 + 15102.2;
    }
    goto LAB_1402955de;
  case 4:
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0x74) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0x74);
    }
    *param_3 = *param_3 + 4;
    if (param_4 == '\0') {
      *(undefined1 *)(param_1 + 0x78) = *(undefined1 *)(*param_3 + param_2);
    }
    else {
      *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(param_1 + 0x78);
    }
    *param_3 = *param_3 + 1;
LAB_1402953ab:
    DAT_14050bdf0 = DAT_14050bdf0 + 1;
    break;
  case 6:
  case 7:
  case 0xc:
  case 0xd:
    FUN_140093cbc(param_1 + 0x10,param_2,param_3,param_4);
    FUN_140093cbc(param_1 + 0x30,param_2,param_3,param_4);
    FUN_140093cbc(param_1 + 0x50,param_2,param_3,param_4);
    if (param_4 == '\0') {
      *(undefined1 *)(param_1 + 9) = *(undefined1 *)(*param_3 + param_2);
    }
    else {
      *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(param_1 + 9);
    }
    *param_3 = *param_3 + 1;
    goto LAB_1402943af;
  case 8:
    goto switchD_1402941bb_caseD_8;
  case 9:
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0x74) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0x74);
    }
    *param_3 = *param_3 + 4;
    sVar9 = FUN_140292ca0(local_c8);
    if (sVar9 == 0x14c6) {
      if (param_4 == '\0') {
        *(undefined4 *)(param_1 + 0x7c) = *(undefined4 *)(*param_3 + param_2);
      }
      else {
        *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0x7c);
      }
      *param_3 = *param_3 + 4;
    }
    goto LAB_140295f2a;
  case 10:
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0xc) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0xc);
    }
    *param_3 = *param_3 + 4;
    if (param_4 == '\0') {
      *(undefined1 *)(param_1 + 0x78) = *(undefined1 *)(*param_3 + param_2);
    }
    else {
      *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(param_1 + 0x78);
    }
    *param_3 = *param_3 + 1;
    DAT_14050bdf4 = DAT_14050bdf4 + 194986.0;
    break;
  case 0xb:
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0xc) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0xc);
    }
    *param_3 = *param_3 + 4;
  case 0x40:
    lVar15 = param_1 + 0x30;
LAB_140294291:
    FUN_140093cbc(lVar15,param_2,param_3,param_4);
    break;
  case 0xe:
    FUN_140093cbc(param_1 + 0x30,param_2,param_3,param_4);
    if (param_4 == '\0') {
      *(undefined1 *)(param_1 + 9) = *(undefined1 *)(*param_3 + param_2);
    }
    else {
      *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(param_1 + 9);
    }
    *param_3 = *param_3 + 1;
    FUN_140280e74(param_1 + 0x70,param_2,param_3,param_4);
    if (param_4 == '\0') {
      FUN_14025cb44(*(undefined8 *)(param_1 + 0xb0),*param_3 + param_2);
      FUN_14025cb5c(*(undefined8 *)(param_1 + 0xb0),0xb4b4b4ff);
      *param_3 = *param_3 + 0x12;
      iVar11 = 0;
      local_c0 = (ulonglong)local_c0._4_4_ << 0x20;
      do {
        iVar11 = FUN_14025ca74(*(undefined8 *)(param_1 + 0xb0),iVar11);
        if ((3 < *(ushort *)(param_5 + 8)) && (iVar11 == 0x1650)) {
          if (DAT_14050bdf4 < 76.1253) {
            DAT_14050bdf0 = DAT_14050bdf0 - DAT_14050bdec;
          }
          FUN_140280e74(&local_c0,param_2,param_3,0);
          puVar1 = (uint *)(*(longlong *)(param_1 + 0xb0) + 0x20);
          *puVar1 = *puVar1 | (uint)local_c0;
          DAT_14050bdf4 = DAT_14050bdf4 + 76493.4;
          FUN_140280e74(&local_c0,param_2,param_3,0);
          DAT_14050bdf4 = DAT_14050bdf4 + 175381.0;
          puVar1 = (uint *)(*(longlong *)(param_1 + 0xb0) + 0x24);
          *puVar1 = *puVar1 | (uint)local_c0;
          break;
        }
        iVar11 = (uint)local_c0 + 1;
        local_c0 = CONCAT44(local_c0._4_4_,iVar11);
      } while (iVar11 < 9);
    }
    else {
      FUN_14025cb74(*(undefined8 *)(param_1 + 0xb0),&local_90);
      FUN_14025cb5c(*(undefined8 *)(param_1 + 0xb0),0xb4b4b4ff);
      DAT_14050bdf4 = DAT_14050bdf4 + 7.0;
      local_d8 = param_4;
      FUN_140093d8c(&local_90,param_2,0x12,param_3);
      lVar15 = 0;
      iVar11 = DAT_14050bdf0;
      do {
        DAT_14050bdf0 = iVar11 + 1;
        if ((3 < *(ushort *)(param_5 + 8)) && ((&local_90)[lVar15] == 0x1650)) {
          DAT_14050bdf0 = iVar11 + 2;
          local_c0._0_4_ = *(undefined4 *)(*(longlong *)(param_1 + 0xb0) + 0x20);
          FUN_140280e74(&local_c0,param_2,param_3,param_4);
          local_c0 = CONCAT44(local_c0._4_4_,*(undefined4 *)(*(longlong *)(param_1 + 0xb0) + 0x24));
          puVar17 = &local_c0;
          goto LAB_1402956da;
        }
        lVar15 = lVar15 + 1;
        iVar11 = DAT_14050bdf0;
      } while (lVar15 < 9);
    }
    break;
  case 0xf:
  case 0x26:
  case 0x32:
    goto switchD_1402941bb_caseD_f;
  case 0x10:
    if (param_4 == '\0') {
      *(undefined1 *)(param_1 + 0x78) = *(undefined1 *)(*param_3 + param_2);
    }
    else {
      *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(param_1 + 0x78);
    }
    *param_3 = *param_3 + 1;
    DAT_14050bdf4 = DAT_14050bdf4 + 9.0;
    break;
  case 0x12:
  case 0x1a:
    if (param_4 == '\0') {
      *(undefined1 *)(param_1 + 9) = *(undefined1 *)(*param_3 + param_2);
    }
    else {
      *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(param_1 + 9);
    }
    *param_3 = *param_3 + 1;
  case 0x1b:
  case 0x27:
    puVar17 = (undefined8 *)(param_1 + 0x74);
LAB_1402956da:
    FUN_140280e74(puVar17,param_2,param_3,param_4);
    break;
  case 0x13:
    if (param_4 != '\0') {
      DAT_14050bdf4 = DAT_14050bdf4 + 2.0;
      DAT_14050bdf0 = DAT_14050bdf0 + 0x44;
      FUN_14025cb74(*(undefined8 *)(param_1 + 0xb0),&local_90);
      local_d8 = param_4;
      FUN_140093d8c(&local_90,param_2,0x12,param_3);
      goto LAB_140294a3d;
    }
    iVar11 = FUN_1402d3d58();
    if (iVar11 % 100 == 0x5a) {
      DAT_14050bdf4 = DAT_14050bdf4 + (float)(int)DAT_14050bdec;
    }
    FUN_14025cb44(*(undefined8 *)(param_1 + 0xb0),*param_3 + param_2);
    *param_3 = *param_3 + 0x12;
    uVar13 = FUN_1400a2050();
    uVar12 = FUN_1400077e8(uVar13);
    uVar12 = FUN_140008a88(uVar12);
    *(undefined4 *)(param_1 + 0x70) = uVar12;
    break;
  case 0x14:
    FUN_140093cbc(param_1 + 0x10,param_2,param_3,param_4);
    if (param_6 == '\0') {
      local_c0 = CONCAT44(local_c0._4_4_,
                          (int)(*(longlong *)(param_1 + 0xa0) - *(longlong *)(param_1 + 0x98) >> 2))
      ;
      DAT_14050bdf0 = DAT_14050bdf0 + 1;
      FUN_140280e74(&local_c0,param_2,param_3,param_4);
      if (param_4 == '\0') {
        FUN_14006e54c((longlong *)(param_1 + 0x98),(longlong)(int)(uint)local_c0);
        DAT_14050bdf0 = DAT_14050bdf0 + 9;
      }
      goto LAB_1402955de;
    }
    break;
  case 0x15:
    FUN_140093cbc(param_1 + 0x10,param_2,param_3,param_4);
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0xc) = 0;
    }
    goto LAB_140295a3d;
  case 0x16:
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0xc) = 0;
    }
    goto LAB_140295f2a;
  case 0x17:
    FUN_140280e74(param_1 + 0xc,param_2,param_3,param_4);
    goto LAB_1402943af;
  case 0x18:
    if (((param_6 == '\0') || (param_4 == '\0')) ||
       ((-1 < *(int *)(param_1 + 0xc) ||
        ((uint)-*(int *)(param_1 + 0xc) <= *(uint *)(param_1 + 0x74))))) {
      puVar17 = (undefined8 *)(param_1 + 0x70);
    }
    else {
      local_c0 = (ulonglong)local_c0._4_4_ << 0x20;
      puVar17 = &local_c0;
    }
    FUN_140280e74(puVar17,param_2,param_3,param_4);
    DAT_14050bdf0 = DAT_14050bdf0 - ((int)DAT_14050bdec + (int)DAT_14050bdf4);
    FUN_140280e74(param_1 + 0xc,param_2,param_3,param_4);
    if (param_6 == '\0') {
      if (DAT_14050bdf4 < 109.595) {
        DAT_14050bdf0 = DAT_14050bdf0 - DAT_14050bdec;
      }
      FUN_140280e74(param_1 + 0x74,param_2,param_3,param_4);
      DAT_14050bdf4 = DAT_14050bdf4 + 153556.0;
      FUN_140280e74(param_1 + 0x7c,param_2,param_3,param_4);
      lVar15 = local_c8;
      if ((param_4 == '\0') && (0x1d < DAT_1403fed70)) {
        if (DAT_14050bdf4 < 109.042) {
          DAT_14050bdf0 = DAT_14050bdf0 - DAT_14050bdec;
        }
        if (*(int *)(param_1 + 0x74) == 0) {
          FUN_140292c44(local_c8,0x40);
        }
        else {
          FUN_140292bec();
        }
        if (*(int *)(param_1 + 0x7c) < 1) {
          FUN_140292c44(lVar15,0x200);
        }
        else {
          FUN_140292bec();
        }
        goto LAB_140295f2a;
      }
    }
    break;
  case 0x19:
    if (param_4 == '\0') {
      *(undefined1 *)(param_1 + 9) = *(undefined1 *)(*param_3 + param_2);
    }
    else {
      *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(param_1 + 9);
    }
    *param_3 = *param_3 + 1;
    local_c0 = CONCAT44(local_c0._4_4_,
                        (int)(*(longlong *)(param_1 + 0xa0) - *(longlong *)(param_1 + 0x98) >> 2));
    FUN_140280e74(&local_c0,param_2,param_3,param_4);
    if (param_4 == '\0') {
      FUN_14006e54c((longlong *)(param_1 + 0x98),(longlong)(int)(uint)local_c0);
      DAT_14050bdf4 = DAT_14050bdf4 + 2.0;
    }
LAB_1402955de:
    if (0 < (int)(uint)local_c0) {
      uVar13 = *(undefined8 *)(param_1 + 0x98);
      iVar11 = (uint)local_c0;
LAB_1402944e5:
      local_d8 = param_4;
      FUN_140093d8c(uVar13,param_2,iVar11 << 2,param_3);
    }
    break;
  case 0x1c:
    if (param_4 == '\0') {
      *(undefined1 *)(param_1 + 9) = *(undefined1 *)(*param_3 + param_2);
    }
    else {
      *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(param_1 + 9);
    }
    *param_3 = *param_3 + 1;
LAB_140295a3d:
    FUN_140280e74(param_1 + 0x74,param_2,param_3,param_4);
    goto switchD_1402941bb_caseD_8;
  case 0x1d:
    if (param_4 == '\0') {
      uVar13 = FUN_1400a2050();
      uVar12 = FUN_1400077e8(uVar13);
      uVar12 = FUN_140008a88(uVar12);
      *(undefined4 *)(param_1 + 0x70) = uVar12;
      *(undefined4 *)(param_1 + 0x74) = 600;
      goto LAB_140294a3d;
    }
    DAT_14050bdf4 = DAT_14050bdf4 + 8.0;
    break;
  case 0x1e:
    if (param_4 == '\0') {
      *(undefined1 *)(param_1 + 0x78) = *(undefined1 *)(*param_3 + param_2);
    }
    else {
      *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(param_1 + 0x78);
    }
    *param_3 = *param_3 + 1;
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0xc) = *(undefined4 *)(*param_3 + param_2);
      goto LAB_1402942d1;
    }
    uVar12 = *(undefined4 *)(param_1 + 0xc);
    goto LAB_1402942bf;
  case 0x1f:
    if (param_4 == '\0') {
      *(undefined1 *)(param_1 + 9) = *(undefined1 *)(*param_3 + param_2);
    }
    else {
      *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(param_1 + 9);
    }
    *param_3 = *param_3 + 1;
    FUN_140093cbc(param_1 + 0x10,param_2,param_3,param_4);
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0x74) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0x74);
    }
    *param_3 = *param_3 + 4;
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0x7c) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0x7c);
    }
    *param_3 = *param_3 + 4;
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0xc) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0xc);
    }
    *param_3 = *param_3 + 4;
    if (param_4 == '\0') {
      *(undefined1 *)(param_1 + 0x78) = *(undefined1 *)(*param_3 + param_2);
    }
    else {
      *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(param_1 + 0x78);
    }
    *param_3 = *param_3 + 1;
    if (param_4 == '\0') {
      **(undefined4 **)(param_1 + 0xc0) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = **(undefined4 **)(param_1 + 0xc0);
    }
    *param_3 = *param_3 + 4;
    if (param_4 == '\0') {
      *(undefined4 *)(*(longlong *)(param_1 + 0xc0) + 4) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(*(longlong *)(param_1 + 0xc0) + 4);
    }
    *param_3 = *param_3 + 4;
    if (param_4 == '\0') {
      *(undefined4 *)(*(longlong *)(param_1 + 0xc0) + 8) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(*(longlong *)(param_1 + 0xc0) + 8);
    }
    *param_3 = *param_3 + 4;
    if (param_4 != '\0') {
      uVar12 = *(undefined4 *)(*(longlong *)(param_1 + 0xc0) + 0xc);
      goto LAB_1402942bf;
    }
    *(undefined4 *)(*(longlong *)(param_1 + 0xc0) + 0xc) = *(undefined4 *)(*param_3 + param_2);
    goto LAB_1402942d1;
  case 0x20:
    iVar11 = (int)(*(longlong *)(param_1 + 0xa0) - *(longlong *)(param_1 + 0x98) >> 2);
    if (param_4 == '\0') {
      iVar11 = *(int *)(*param_3 + param_2);
    }
    else {
      *(int *)(*param_3 + param_2) = iVar11;
    }
    *param_3 = *param_3 + 4;
    DAT_14050bdf0 = DAT_14050bdf0 + 1;
    goto LAB_1402944c3;
  case 0x21:
    if (((param_6 == '\0') || (local_c8 == 0)) || (sVar9 = FUN_140292ca0(local_c8), sVar9 == 0xd42))
    goto LAB_14029428d;
    break;
  case 0x22:
    if (param_6 == '\0') {
      if (param_4 != '\0') {
        uVar12 = *(undefined4 *)(param_1 + 0x74);
        goto LAB_140294bdc;
      }
      *(undefined4 *)(param_1 + 0x74) = *(undefined4 *)(*param_3 + param_2);
      goto LAB_140294bee;
    }
    break;
  case 0x23:
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0x7c) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0x7c);
    }
    *param_3 = *param_3 + 4;
LAB_14029428d:
    lVar15 = param_1 + 0x10;
    goto LAB_140294291;
  case 0x24:
    FUN_140093cbc(param_1 + 0x10,param_2,param_3,param_4);
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0x7c) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      uVar12 = *(undefined4 *)(param_1 + 0x7c);
LAB_1402949b3:
      *(undefined4 *)(*param_3 + param_2) = uVar12;
    }
    goto LAB_1402949c5;
  case 0x25:
    FUN_140093cbc(param_1 + 0x10,param_2,param_3,param_4);
    DAT_14050bdf0 = DAT_14050bdf0 + 6;
    iVar11 = (int)(*(longlong *)(param_1 + 0xa0) - *(longlong *)(param_1 + 0x98) >> 2);
    if (param_4 == '\0') {
      iVar11 = *(int *)(*param_3 + param_2);
    }
    else {
      *(int *)(*param_3 + param_2) = iVar11;
    }
    *param_3 = *param_3 + 4;
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0x74) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0x74);
    }
    *param_3 = *param_3 + 4;
    if (param_4 == '\0') {
      FUN_14006e54c((longlong *)(param_1 + 0x98),(longlong)iVar11);
    }
    if (iVar11 < 1) break;
    uVar13 = *(undefined8 *)(param_1 + 0x98);
    goto LAB_1402944e5;
  case 0x28:
    goto switchD_1402941bb_caseD_28;
  case 0x29:
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0x7c) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0x7c);
    }
    *param_3 = *param_3 + 4;
LAB_140294a3d:
    DAT_14050bdf0 = DAT_14050bdf0 - ((int)DAT_14050bdec + (int)DAT_14050bdf4);
    break;
  case 0x2a:
    if (param_4 != '\0') {
      *(undefined1 *)(*param_3 + param_2) = 0;
    }
    *param_3 = *param_3 + 1;
    if (param_6 == '\0') {
      DAT_14050bdf4 = DAT_14050bdf4 + 169002.0;
      goto switchD_1402941bb_caseD_8;
    }
    break;
  case 0x2b:
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0x7c) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0x7c);
    }
    *param_3 = *param_3 + 4;
    if (param_4 != '\0') {
      uVar12 = *(undefined4 *)(param_1 + 0xc);
      goto LAB_1402949b3;
    }
    *(undefined4 *)(param_1 + 0xc) = *(undefined4 *)(*param_3 + param_2);
LAB_1402949c5:
    *param_3 = *param_3 + 4;
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0x70) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0x70);
    }
    *param_3 = *param_3 + 4;
switchD_1402941bb_caseD_f:
    if (param_4 != '\0') {
      uVar12 = *(undefined4 *)(param_1 + 0x74);
      goto LAB_1402942bf;
    }
    *(undefined4 *)(param_1 + 0x74) = *(undefined4 *)(*param_3 + param_2);
    goto LAB_1402942d1;
  case 0x2c:
    if (param_4 == '\0') {
      *(undefined1 *)(param_1 + 9) = *(undefined1 *)(*param_3 + param_2);
    }
    else {
      *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(param_1 + 9);
    }
    *param_3 = *param_3 + 1;
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0xc) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0xc);
    }
    *param_3 = *param_3 + 4;
    DAT_14050bdf0 = DAT_14050bdf0 + 0x5b;
    iVar11 = (int)(*(longlong *)(param_1 + 0xa0) - *(longlong *)(param_1 + 0x98) >> 2);
LAB_1402944b0:
    if (param_4 == '\0') {
      iVar11 = *(int *)(*param_3 + param_2);
    }
    else {
      *(int *)(*param_3 + param_2) = iVar11;
    }
    *param_3 = *param_3 + 4;
LAB_1402944c3:
    if (param_4 == '\0') {
      FUN_14006e54c(param_1 + 0x98,(longlong)iVar11);
    }
    if (iVar11 < 1) break;
    uVar13 = *(undefined8 *)(param_1 + 0x98);
    goto LAB_1402944e5;
  case 0x2d:
    if (param_6 == '\0') {
      FUN_140093cbc(param_1 + 0x10,param_2,param_3,param_4);
      DAT_14050bdf4 = DAT_14050bdf4 + 6.0;
      if (param_4 == '\0') {
        *(undefined4 *)(param_1 + 0x70) = *(undefined4 *)(*param_3 + param_2);
      }
      else {
        *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0x70);
      }
      *param_3 = *param_3 + 4;
      if (param_4 == '\0') {
        *(undefined4 *)(param_1 + 0x7c) = *(undefined4 *)(*param_3 + param_2);
      }
      else {
        *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0x7c);
      }
      *param_3 = *param_3 + 4;
      if (param_4 == '\0') {
        *(undefined4 *)(param_1 + 0x74) = *(undefined4 *)(*param_3 + param_2);
      }
      else {
        *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0x74);
      }
      *param_3 = *param_3 + 4;
      if (param_4 == '\0') {
        *(undefined4 *)(param_1 + 0xc) = *(undefined4 *)(*param_3 + param_2);
      }
      else {
        *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0xc);
      }
      *param_3 = *param_3 + 4;
      if (param_4 == '\0') {
        *(undefined1 *)(param_1 + 9) = *(undefined1 *)(*param_3 + param_2);
      }
      else {
        *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(param_1 + 9);
      }
      *param_3 = *param_3 + 1;
      DAT_14050bdf0 = DAT_14050bdf0 - ((int)DAT_14050bdec + (int)DAT_14050bdf4);
    }
    lVar15 = local_c8;
    if (param_4 == '\0') {
      *(undefined1 *)(param_1 + 0x78) = 0;
    }
    goto LAB_140295f2a;
  case 0x2f:
    FUN_140093cbc(param_1 + 0x10,param_2,param_3,param_4);
    DAT_14050bdf4 = DAT_14050bdf4 + 0.0;
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0x7c) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0x7c);
    }
    *param_3 = *param_3 + 4;
switchD_1402941bb_caseD_8:
    if (param_4 == '\0') {
      *(undefined1 *)(param_1 + 0x78) = *(undefined1 *)(*param_3 + param_2);
    }
    else {
      uVar6 = *(undefined1 *)(param_1 + 0x78);
LAB_14029420a:
      *(undefined1 *)(*param_3 + param_2) = uVar6;
    }
LAB_14029421c:
    *param_3 = *param_3 + 1;
    break;
  case 0x30:
    FUN_140093cbc(param_1 + 0x10,param_2,param_3,param_4);
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0x7c) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0x7c);
    }
    *param_3 = *param_3 + 4;
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0x74) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0x74);
    }
    *param_3 = *param_3 + 4;
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0x70) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0x70);
    }
    *param_3 = *param_3 + 4;
    if (param_4 == '\0') {
      uVar12 = *(undefined4 *)(*param_3 + param_2);
      *param_3 = *param_3 + 4;
      FUN_14025cb5c(*(undefined8 *)(param_1 + 0xb0),uVar12);
      uVar10 = *(undefined2 *)(*param_3 + param_2);
      *param_3 = *param_3 + 2;
      DAT_14050bdf0 = DAT_14050bdf0 - ((int)DAT_14050bdec + (int)DAT_14050bdf4);
      FUN_14025cba4(*(undefined8 *)(param_1 + 0xb0),4,uVar10);
      uVar10 = *(undefined2 *)(*param_3 + param_2);
      *param_3 = *param_3 + 2;
      DAT_14050bdf0 = DAT_14050bdf0 + 0x33;
      FUN_14025cba4(*(undefined8 *)(param_1 + 0xb0),0,uVar10);
      uVar10 = *(undefined2 *)(*param_3 + param_2);
      *param_3 = *param_3 + 2;
      FUN_14025cba4(*(undefined8 *)(param_1 + 0xb0),7,uVar10);
      DAT_14050bdf4 = DAT_14050bdf4 + -12436.8;
      if (3 < *(ushort *)(param_5 + 8)) {
        DAT_14050bdf4 = DAT_14050bdf4 + 7.0;
        iVar11 = FUN_14025ca74(*(undefined8 *)(param_1 + 0xb0),4);
        if ((((3 < *(ushort *)(param_5 + 8)) && (iVar11 == 0x1650)) ||
            ((iVar11 = FUN_14025ca74(*(undefined8 *)(param_1 + 0xb0),0),
             3 < *(ushort *)(param_5 + 8) && (iVar11 == 0x1650)))) ||
           ((iVar11 = FUN_14025ca74(*(undefined8 *)(param_1 + 0xb0),7), 3 < *(ushort *)(param_5 + 8)
            && (iVar11 == 0x1650)))) {
          DAT_14050bdf0 = DAT_14050bdf0 - ((int)DAT_14050bdec + (int)DAT_14050bdf4);
          uVar4 = *(uint *)(*param_3 + param_2);
          *param_3 = *param_3 + 4;
          puVar1 = (uint *)(*(longlong *)(param_1 + 0xb0) + 0x20);
          *puVar1 = *puVar1 | uVar4;
          uVar4 = *(uint *)(*param_3 + param_2);
          *param_3 = *param_3 + 4;
          puVar1 = (uint *)(*(longlong *)(param_1 + 0xb0) + 0x24);
          *puVar1 = *puVar1 | uVar4;
        }
      }
      if (8 < *(ushort *)(param_5 + 8)) {
        uVar12 = *(undefined4 *)(*param_3 + param_2);
        *param_3 = *param_3 + 4;
        FUN_14025cb68(*(undefined8 *)(param_1 + 0xb0),uVar12);
      }
    }
    else {
      DAT_14050bdf0 = DAT_14050bdf0 - ((int)DAT_14050bdec + (int)DAT_14050bdf4);
      FUN_14025cb74(*(undefined8 *)(param_1 + 0xb0),&local_90);
      DAT_14050bdf4 = DAT_14050bdf4 + 3.0;
      uVar12 = FUN_14025ca5c(*(undefined8 *)(param_1 + 0xb0));
      *(undefined4 *)(*param_3 + param_2) = uVar12;
      *param_3 = *param_3 + 4;
      *(short *)(*param_3 + param_2) = local_88;
      *param_3 = *param_3 + 2;
      *(ushort *)(*param_3 + param_2) = CONCAT11(local_90._1_1_,(undefined1)local_90);
      *param_3 = *param_3 + 2;
      *(short *)(*param_3 + param_2) = local_82;
      *param_3 = *param_3 + 2;
      DAT_14050bdf4 = DAT_14050bdf4 + 185001.0;
      if ((3 < *(ushort *)(param_5 + 8)) &&
         ((local_88 == 0x1650 ||
          ((3 < *(ushort *)(param_5 + 8) &&
           ((CONCAT11(local_90._1_1_,(undefined1)local_90) == 0x1650 ||
            ((3 < *(ushort *)(param_5 + 8) && (local_82 == 0x1650)))))))))) {
        *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(*(longlong *)(param_1 + 0xb0) + 0x20);
        *param_3 = *param_3 + 4;
        DAT_14050bdf0 = DAT_14050bdf0 + 1;
        *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(*(longlong *)(param_1 + 0xb0) + 0x24);
        *param_3 = *param_3 + 4;
      }
      if (8 < *(ushort *)(param_5 + 8)) {
        DAT_14050bdf4 = DAT_14050bdf4 + 1.0;
        uVar12 = FUN_14025ca68(*(undefined8 *)(param_1 + 0xb0));
        goto LAB_1402942bf;
      }
    }
    break;
  case 0x31:
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0x7c) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0x7c);
    }
    *param_3 = *param_3 + 4;
    DAT_14050bdf0 = DAT_14050bdf0 - ((int)DAT_14050bdec + (int)DAT_14050bdf4);
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0xc) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0xc);
    }
    *param_3 = *param_3 + 4;
    if (param_4 == '\0') {
      *(undefined1 *)(param_1 + 9) = *(undefined1 *)(*param_3 + param_2);
    }
    else {
      *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(param_1 + 9);
    }
    *param_3 = *param_3 + 1;
    if (DAT_14050bdf4 < 162.626) {
      DAT_14050bdf0 = DAT_14050bdf0 - DAT_14050bdec;
    }
    goto LAB_140295f2a;
  case 0x33:
    if (param_6 == '\0') {
      iVar11 = (int)(*(longlong *)(param_1 + 0xa0) - *(longlong *)(param_1 + 0x98) >> 2);
      if (DAT_14050bdf4 < 155.392) {
        DAT_14050bdf0 = DAT_14050bdf0 - DAT_14050bdec;
      }
      goto LAB_1402944b0;
    }
    break;
  case 0x34:
    if (param_6 != '\0') break;
    if (param_4 == '\0') {
      *(undefined1 *)(param_1 + 9) = *(undefined1 *)(*param_3 + param_2);
    }
    else {
      *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(param_1 + 9);
    }
    *param_3 = *param_3 + 1;
    if (DAT_14050bdf4 < 62.8189) {
      DAT_14050bdf0 = DAT_14050bdf0 - DAT_14050bdec;
    }
    if (param_4 == '\0') {
      *(undefined1 *)(param_1 + 0x78) = *(undefined1 *)(*param_3 + param_2);
    }
    else {
      *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(param_1 + 0x78);
    }
    *param_3 = *param_3 + 1;
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0x7c) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0x7c);
    }
    *param_3 = *param_3 + 4;
    if (*(byte *)(param_1 + 0x78) < 2) {
      *(undefined1 *)(param_1 + 0x78) = 2;
    }
    if (0x14 < *(byte *)(param_1 + 0x78)) {
      *(undefined1 *)(param_1 + 0x78) = 0x14;
    }
    if (*(int *)(param_1 + 0x7c) < 10) {
      *(undefined4 *)(param_1 + 0x7c) = 10;
    }
    if (0xfa < *(int *)(param_1 + 0x7c)) {
      *(undefined4 *)(param_1 + 0x7c) = 0xfa;
    }
    goto LAB_140295f2a;
  case 0x35:
    if (param_6 != '\0') {
      FUN_140280e74(param_1 + 0x7c,param_2,param_3,param_4);
      lVar15 = param_1 + 0xc;
      goto LAB_140295f17;
    }
    break;
  case 0x36:
    FUN_140093cbc(param_1 + 0x10,param_2,param_3,param_4);
LAB_1402943af:
    *(undefined4 *)(param_1 + 0x70) = 0;
    break;
  case 0x37:
    if (param_6 != '\0') {
      if (param_4 == '\0') {
        *(undefined4 *)(param_1 + 0x7c) = *(undefined4 *)(*param_3 + param_2);
      }
      else {
        *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0x7c);
      }
      *param_3 = *param_3 + 4;
      iVar11 = (int)(*(longlong *)(param_1 + 0xa0) - *(longlong *)(param_1 + 0x98) >> 2);
      if (param_4 == '\0') {
        iVar11 = *(int *)(*param_3 + param_2);
      }
      else {
        *(int *)(*param_3 + param_2) = iVar11;
      }
      *param_3 = *param_3 + 4;
      if (param_4 == '\0') {
        FUN_14006e54c((longlong *)(param_1 + 0x98),(longlong)iVar11);
      }
      if (0 < iVar11) {
        local_d8 = param_4;
        FUN_140093d8c(*(undefined8 *)(param_1 + 0x98),param_2,iVar11 << 2,param_3);
      }
      goto switchD_1402941bb_caseD_f;
    }
    break;
  case 0x38:
    FUN_140093cbc(param_1 + 0x30,param_2,param_3,param_4);
    goto switchD_1402941bb_caseD_28;
  case 0x39:
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0x74) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0x74);
    }
    *param_3 = *param_3 + 4;
    DAT_14050bdf0 = DAT_14050bdf0 + 0x4d;
    break;
  case 0x3a:
    if (param_6 == '\0') {
      if (DAT_14050bdf4 < 168.76) {
        DAT_14050bdf0 = DAT_14050bdf0 - DAT_14050bdec;
      }
      if (param_4 == '\0') {
        *(undefined1 *)(param_1 + 0x78) = *(undefined1 *)(*param_3 + param_2);
      }
      else {
        *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(param_1 + 0x78);
      }
      *param_3 = *param_3 + 1;
      if (param_4 == '\0') {
        *(undefined4 *)(param_1 + 0x7c) = *(undefined4 *)(*param_3 + param_2);
      }
      else {
        *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(param_1 + 0x7c);
      }
      *param_3 = *param_3 + 4;
      DAT_14050bdf0 = DAT_14050bdf0 + 0x1c;
      goto LAB_14029428d;
    }
    break;
  case 0x3b:
    if (param_6 == '\0') {
      FUN_140093cbc(param_1 + 0x30,param_2,param_3,param_4);
      DAT_14050bdf4 = DAT_14050bdf4 + 1.0;
      lVar15 = param_1 + 0x10;
      goto LAB_1402941f6;
    }
    break;
  case 0x3c:
    FUN_140280e74(param_1 + 0x7c,param_2,param_3,param_4);
    if (param_4 == '\0') {
      *(undefined1 *)(param_1 + 0x80) = *(undefined1 *)(*param_3 + param_2);
      goto LAB_14029421c;
    }
    uVar6 = *(undefined1 *)(param_1 + 0x80);
    goto LAB_14029420a;
  case 0x3d:
    if (param_4 == '\0') {
      *(undefined4 *)(*(longlong *)(param_1 + 200) + 0xc) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(*(longlong *)(param_1 + 200) + 0xc);
    }
    *param_3 = *param_3 + 4;
    if (param_4 == '\0') {
      *(undefined1 *)(*(longlong *)(param_1 + 200) + 0x10) = *(undefined1 *)(*param_3 + param_2);
    }
    else {
      *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(*(longlong *)(param_1 + 200) + 0x10);
    }
    *param_3 = *param_3 + 1;
    if (param_4 == '\0') {
      *(undefined1 *)(*(longlong *)(param_1 + 200) + 0x11) = *(undefined1 *)(*param_3 + param_2);
    }
    else {
      *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(*(longlong *)(param_1 + 200) + 0x11);
    }
    *param_3 = *param_3 + 1;
    if (param_4 == '\0') {
      *(undefined4 *)(*(longlong *)(param_1 + 200) + 8) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(*(longlong *)(param_1 + 200) + 8);
    }
    *param_3 = *param_3 + 4;
    if (param_4 == '\0') {
      **(undefined4 **)(param_1 + 200) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = **(undefined4 **)(param_1 + 200);
    }
    *param_3 = *param_3 + 4;
    if (param_4 == '\0') {
      *(undefined4 *)(*(longlong *)(param_1 + 200) + 4) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(*(longlong *)(param_1 + 200) + 4);
    }
    *param_3 = *param_3 + 4;
    if (param_4 == '\0') {
      *(undefined4 *)(*(longlong *)(param_1 + 200) + 0x14) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(*(longlong *)(param_1 + 200) + 0x14);
    }
    *param_3 = *param_3 + 4;
    if (param_4 == '\0') {
      *(undefined4 *)(*(longlong *)(param_1 + 200) + 0x18) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(*(longlong *)(param_1 + 200) + 0x18);
    }
    *param_3 = *param_3 + 4;
    if (param_4 == '\0') {
      *(undefined4 *)(*(longlong *)(param_1 + 200) + 0x1c) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(*(longlong *)(param_1 + 200) + 0x1c);
    }
    *param_3 = *param_3 + 4;
    if (param_4 == '\0') {
      *(undefined4 *)(*(longlong *)(param_1 + 200) + 0x20) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(*(longlong *)(param_1 + 200) + 0x20);
    }
    *param_3 = *param_3 + 4;
    if (param_4 != '\0') {
      uVar6 = *(undefined1 *)(*(longlong *)(param_1 + 200) + 0x24);
      goto LAB_14029420a;
    }
    *(undefined1 *)(*(longlong *)(param_1 + 200) + 0x24) = *(undefined1 *)(*param_3 + param_2);
    goto LAB_14029421c;
  case 0x3e:
    if (param_4 == '\0') {
      **(undefined4 **)(param_1 + 0xd0) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = **(undefined4 **)(param_1 + 0xd0);
    }
    *param_3 = *param_3 + 4;
    if (param_4 == '\0') {
      *(undefined4 *)(*(longlong *)(param_1 + 0xd0) + 4) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(*(longlong *)(param_1 + 0xd0) + 4);
    }
    *param_3 = *param_3 + 4;
    if (param_4 == '\0') {
      *(undefined1 *)(*(longlong *)(param_1 + 0xd0) + 8) = *(undefined1 *)(*param_3 + param_2);
    }
    else {
      *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(*(longlong *)(param_1 + 0xd0) + 8);
    }
    *param_3 = *param_3 + 1;
    if (param_4 == '\0') {
      *(undefined1 *)(*(longlong *)(param_1 + 0xd0) + 9) = *(undefined1 *)(*param_3 + param_2);
    }
    else {
      *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(*(longlong *)(param_1 + 0xd0) + 9);
    }
    *param_3 = *param_3 + 1;
    if (param_6 != '\0') {
      DAT_14050bdf4 = DAT_14050bdf4 + 2.0;
      if (**(int **)(param_1 + 0xd0) == 0) {
        *(undefined4 *)(param_1 + 0x7c) = 0;
      }
      else {
        uVar12 = FUN_14027db34();
        *(undefined4 *)(param_1 + 0x7c) = uVar12;
      }
      goto switchD_1402941bb_caseD_28;
    }
    break;
  case 0x3f:
    local_a8 = (longlong *)(param_1 + 0xd8);
    lVar15 = *(longlong *)(param_1 + 0xe0) - *local_a8;
    lVar15 = lVar15 / 6 + (lVar15 >> 0x3f);
    uVar18 = (lVar15 >> 3) - (lVar15 >> 0x3f);
    if (param_4 == '\0') {
      uVar18 = (ulonglong)*(uint *)(*param_3 + param_2);
    }
    else {
      *(int *)(*param_3 + param_2) = (int)uVar18;
    }
    *param_3 = *param_3 + 4;
    if (param_4 == '\0') {
      FUN_1402984a0(local_a8);
    }
    plVar5 = local_a8;
    if (0 < (int)uVar18) {
      local_b0 = 0;
      local_c0 = 0;
      uVar18 = uVar18 & 0xffffffff;
      do {
        DAT_14050bdf0 = DAT_14050bdf0 - ((int)DAT_14050bdec + (int)DAT_14050bdf4);
        if (param_4 == '\0') {
          *(undefined4 *)(local_b0 + 0x28 + *plVar5) = *(undefined4 *)(*param_3 + param_2);
        }
        else {
          *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(local_b0 + 0x28 + *plVar5);
        }
        *param_3 = *param_3 + 4;
        if (param_4 == '\0') {
          *(undefined1 *)(local_b0 + 0x2c + *plVar5) = *(undefined1 *)(*param_3 + param_2);
        }
        else {
          *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(local_b0 + 0x2c + *plVar5);
        }
        *param_3 = *param_3 + 1;
        if (param_4 == '\0') {
          *(undefined4 *)(local_b0 + 0x20 + *plVar5) = *(undefined4 *)(*param_3 + param_2);
        }
        else {
          *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(local_b0 + 0x20 + *plVar5);
        }
        *param_3 = *param_3 + 4;
        if (param_4 == '\0') {
          *(undefined4 *)(local_b0 + 0x24 + *plVar5) = *(undefined4 *)(*param_3 + param_2);
        }
        else {
          *(undefined4 *)(*param_3 + param_2) = *(undefined4 *)(local_b0 + 0x24 + *plVar5);
        }
        *param_3 = *param_3 + 4;
        FUN_140093cbc(*plVar5 + local_c0,param_2,param_3,
                      CONCAT71((int7)((ulonglong)local_c0 >> 8),param_4));
        local_c0 = local_c0 + 0x30;
        local_b0 = local_b0 + 0x30;
        uVar18 = uVar18 - 1;
        param_1 = local_a0;
      } while (uVar18 != 0);
    }
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0x70) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      uVar12 = *(undefined4 *)(param_1 + 0x70);
LAB_140294bdc:
      *(undefined4 *)(*param_3 + param_2) = uVar12;
    }
LAB_140294bee:
    *param_3 = *param_3 + 4;
switchD_1402941bb_caseD_28:
    if (param_4 == '\0') {
      *(undefined4 *)(param_1 + 0x7c) = *(undefined4 *)(*param_3 + param_2);
    }
    else {
      uVar12 = *(undefined4 *)(param_1 + 0x7c);
LAB_1402942bf:
      *(undefined4 *)(*param_3 + param_2) = uVar12;
    }
LAB_1402942d1:
    *param_3 = *param_3 + 4;
    break;
  case 0x43:
    FUN_140280e74(param_1 + 0x7c,param_2,param_3,param_4);
    DAT_14050bdf4 = DAT_14050bdf4 + 37760.9;
    local_c0 = CONCAT44(local_c0._4_4_,
                        (int)(*(longlong *)(param_1 + 0xa0) - *(longlong *)(param_1 + 0x98) >> 2));
    FUN_140280e74(&local_c0,param_2,param_3,param_4);
    iVar11 = (uint)local_c0;
    if (param_4 == '\0') {
      FUN_14006e54c(param_1 + 0x98,(longlong)(int)(uint)local_c0);
    }
    goto LAB_140295cdd;
  case 0x44:
    FUN_140280e74(param_1 + 0x7c,param_2,param_3,param_4);
    FUN_140093cbc(param_1 + 0x50,param_2,param_3,param_4);
    FUN_140093cbc(param_1 + 0x10,param_2,param_3,param_4);
    local_c0 = CONCAT44(local_c0._4_4_,
                        (int)(*(longlong *)(param_1 + 0xa0) - *(longlong *)(param_1 + 0x98) >> 2));
    FUN_140280e74(&local_c0,param_2,param_3,param_4);
    iVar11 = (uint)local_c0;
    if (param_4 == '\0') {
      FUN_14006e54c(param_1 + 0x98,(longlong)(int)(uint)local_c0);
      DAT_14050bdf4 = DAT_14050bdf4 + 5.0;
    }
LAB_140295cdd:
    if (iVar11 < 1) break;
    uVar13 = *(undefined8 *)(param_1 + 0x98);
    goto LAB_1402944e5;
  case 0x45:
  case 0x46:
    FUN_140280e74(param_1 + 0x120,param_2,param_3,param_4);
    FUN_140280e74(param_1 + 0x124,param_2,param_3,param_4);
    FUN_140280e74(param_1 + 0x7c,param_2,param_3,param_4);
    if (7 < *(ushort *)(param_5 + 8)) {
      lVar15 = param_1 + 300;
      goto LAB_140295f17;
    }
    break;
  case 0x47:
    FUN_140280e74(param_1 + 0x120,param_2,param_3,param_4);
    FUN_140280e74(param_1 + 0x124,param_2,param_3,param_4);
    DAT_14050bdf0 = DAT_14050bdf0 + 0x51;
    FUN_140280e74(param_1 + 0x7c,param_2,param_3,param_4);
    if (7 < *(ushort *)(param_5 + 8)) {
      FUN_140280e74(param_1 + 300,param_2,param_3,param_4);
      DAT_14050bdf0 = DAT_14050bdf0 + 1;
    }
    FUN_140280e74(*(undefined8 *)(param_1 + 0xd0),param_2,param_3,param_4);
    FUN_140280e74(*(longlong *)(param_1 + 0xd0) + 4,param_2,param_3,param_4);
    if (param_4 == '\0') {
      *(undefined1 *)(*(longlong *)(param_1 + 0xd0) + 8) = *(undefined1 *)(*param_3 + param_2);
    }
    else {
      *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(*(longlong *)(param_1 + 0xd0) + 8);
    }
    *param_3 = *param_3 + 1;
    if (param_4 == '\0') {
      *(undefined1 *)(*(longlong *)(param_1 + 0xd0) + 9) = *(undefined1 *)(*param_3 + param_2);
    }
    else {
      *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(*(longlong *)(param_1 + 0xd0) + 9);
    }
    *param_3 = *param_3 + 1;
    FUN_140280e74(param_1 + 0xc,param_2,param_3,param_4);
    lVar15 = param_1 + 0x128;
    goto LAB_140295f17;
  case 0x48:
    FUN_140280e74(param_1 + 0x130,param_2,param_3,param_4);
    FUN_140280e74(param_1 + 0x134,param_2,param_3,param_4);
    lVar15 = param_1 + 0x138;
    goto LAB_140295f17;
  case 0x49:
    lVar15 = param_1 + 0x7c;
LAB_140295f17:
    FUN_140280e74(lVar15,param_2,param_3,param_4);
  }
  lVar15 = local_c8;
LAB_140295f2a:
  uVar10 = FUN_140292ca0(lVar15);
  uVar13 = FUN_1400a20d8();
  piVar14 = (int *)FUN_140278860(uVar13,uVar10);
  if (piVar14 != (int *)0x0) {
    if (((uint)piVar14[0x1d] >> 9 & 1) == 0) {
      if ((*piVar14 == 0x1992) && (4 < *(ushort *)(param_5 + 8))) {
        FUN_140280e74(param_1 + 0x100,param_2,param_3,param_4);
        FUN_140280e74(param_1 + 0x108,param_2,param_3,param_4);
        FUN_140280e74(param_1 + 0x104,param_2,param_3,param_4);
        FUN_140280e74(param_1 + 0x114,param_2,param_3,param_4);
        FUN_140280e74(param_1 + 0x10c,param_2,param_3,param_4);
        DAT_14050bdf4 = DAT_14050bdf4 + 187389.0;
        FUN_140280e74(param_1 + 0x110,param_2,param_3,param_4);
        DAT_14050bdf0 = DAT_14050bdf0 + 1;
        if ((10 < *(ushort *)(param_5 + 8)) && (param_6 == '\0')) {
          FUN_140297db0(param_1 + 0x140,param_2,param_3,param_4);
          DAT_14050bdf0 = DAT_14050bdf0 - ((int)DAT_14050bdec + (int)DAT_14050bdf4);
        }
      }
      else if ((*(char *)(param_1 + 8) == '*') &&
              ((10 < *(ushort *)(param_5 + 8) && (param_6 == '\0')))) {
        FUN_140297db0(param_1 + 0x140,param_2,param_3,param_4);
      }
    }
    else {
      if (*piVar14 != 0x16b6) {
        if (param_4 == '\0') {
          *(undefined1 *)(param_1 + 9) = *(undefined1 *)(*param_3 + param_2);
        }
        else {
          *(undefined1 *)(*param_3 + param_2) = *(undefined1 *)(param_1 + 9);
        }
        *param_3 = *param_3 + 1;
      }
      FUN_140280e74(param_1 + 0xf0,param_2,param_3,param_4);
      FUN_140280e74(param_1 + 0xf4,param_2,param_3,param_4);
      FUN_140280e74(param_1 + 0xf8,param_2,param_3,param_4);
      FUN_140280e74(param_1 + 0xfc,param_2,param_3,param_4);
    }
  }
LAB_1402960fc:
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_70);
  return;
}
