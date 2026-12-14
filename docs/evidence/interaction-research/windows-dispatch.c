
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1401a66b8(longlong param_1,byte *param_2)

{
  byte bVar1;
  int iVar2;
  char cVar3;
  ushort uVar4;
  undefined2 uVar5;
  short sVar6;
  ushort uVar7;
  int iVar8;
  DWORD DVar9;
  undefined4 uVar10;
  DWORD DVar11;
  uint uVar12;
  undefined8 uVar13;
  longlong lVar14;
  longlong lVar15;
  undefined4 *puVar16;
  longlong lVar17;
  longlong lVar18;
  int *piVar19;
  longlong *plVar20;
  undefined8 uVar21;
  FILE *_File;
  void *_Str;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *pbVar22;
  undefined8 *puVar23;
  int iVar24;
  char *pcVar25;
  bool bVar26;
  undefined1 auStackY_548 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_4f8 [2];
  bool local_4e8;
  undefined1 local_4e7;
  undefined8 local_4e0;
  longlong *local_4d0;
  ulonglong local_4c8;
  short local_4c0;
  undefined8 local_4b8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_4b0;
  undefined7 uStack_4af;
  undefined8 local_4a0;
  ulonglong local_498;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_490 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_470 [2];
  undefined1 local_46e;
  undefined1 local_46d;
  undefined4 local_46c;
  undefined4 local_468;
  undefined4 local_45c;
  undefined4 local_458;
  float local_454;
  float local_450;
  float local_44c;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_438 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_418 [32];
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_3f8 [32];
  char local_3d8 [16];
  undefined4 local_3c8;
  undefined4 local_3c4;
  undefined1 local_3b8 [32];
  longlong local_398;
  undefined4 local_390 [4];
  undefined4 local_380;
  undefined4 local_37c;
  longlong local_350;
  undefined1 local_228 [432];
  ulonglong local_78;

  local_4b8 = 0xfffffffffffffffe;
  local_78 = DAT_1403fff60 ^ (ulonglong)auStackY_548;
  DAT_14040b380 = DAT_14040b380 + 248265.0;
  FUN_14015f560(param_1 + 0x2a8);
  DAT_14040b37c = DAT_14040b37c + 3;
  FUN_1401aa80c(param_1);
  DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
  uVar13 = FUN_140285950(param_2);
  bVar1 = *param_2;
  if (bVar1 < 0x13) {
    if (bVar1 == 0x12) {
      if (*(longlong *)(param_1 + 0x128) == 0) {
        return;
      }
      lVar14 = FUN_1400a6e70();
      lVar14 = FUN_1402564a0(lVar14 + 0x148,*(undefined4 *)(param_2 + 4));
      if (lVar14 == 0) {
        return;
      }
      DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
      FUN_1402468b8(lVar14,*(undefined4 *)(param_2 + 0x2c));
      return;
    }
    if (bVar1 < 10) {
      if (bVar1 == 9) {
        local_4e0 = (int *)((ulonglong)local_4e0._4_4_ << 0x20);
        if (DAT_14040b380 < 85.7209) {
          DAT_14040b37c = DAT_14040b37c - DAT_14040b378;
        }
        lVar14 = param_1 + 0x1b0;
        uVar13 = FUN_140285950(param_2);
        FUN_140289590(lVar14,uVar13,&local_4e0,0);
        FUN_140289ff4(lVar14);
        FUN_14028a034(lVar14);
        FUN_140289b34(lVar14);
        *(undefined4 *)(param_1 + 0x100) = *(undefined4 *)(param_2 + 0x14);
        FUN_1401b81d4();
        goto LAB_1401a79e7;
      }
      lVar14 = 0;
      if (bVar1 == 0) {
        lVar14 = FUN_1400a6e70();
        plVar20 = (longlong *)FUN_1402564a0(lVar14 + 0x148,*(undefined4 *)(param_2 + 4));
        if (plVar20 == (longlong *)0x0) {
          return;
        }
        (**(code **)(*plVar20 + 0x28))(plVar20,param_2);
        return;
      }
      if (bVar1 == 1) {
        DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
        _eh_vector_constructor_iterator_
                  (local_3d8,0x48,6,(_func_void_void_ptr *)&LAB_14000a508,FUN_1400983f0);
        cVar3 = FUN_140099300(local_3d8,uVar13,*(undefined4 *)(param_2 + 0x34),0);
        if (cVar3 != '\0') {
          _eh_vector_constructor_iterator_
                    (local_228,0x48,6,(_func_void_void_ptr *)&LAB_14000a508,FUN_1400983f0);
          FUN_140099584(local_3d8,local_228,1);
          if (*(int *)(param_2 + 4) == -1) {
            if (DAT_14040b380 < 127.128) {
              DAT_14040b37c = DAT_14040b37c - DAT_14040b378;
            }
            if (*(int *)(param_2 + 0x14) == -1) {
              uVar13 = FUN_14006a564(param_1 + 0x48,local_3b8);
              FUN_14000b160(uVar13,local_228);
              if (DAT_14040b380 < 136.262) {
                DAT_14040b37c = DAT_14040b37c - DAT_14040b378;
              }
            }
            else {
              FUN_1400068b8();
              uVar13 = FUN_1400a2098();
              FUN_140067acc(uVar13,param_1,*(undefined4 *)(param_2 + 0x14),local_3b8);
              DAT_14040b37c = DAT_14040b37c + 0x28;
            }
          }
          else {
            lVar14 = FUN_1400a6e70();
            lVar14 = FUN_1402564a0(lVar14 + 0x148,*(undefined4 *)(param_2 + 4));
            if (lVar14 != 0) {
              FUN_1400068b8();
              uVar13 = FUN_1400a2098();
              FUN_140067acc(uVar13,lVar14 + 0x50,*(undefined4 *)(param_2 + 0x14),local_3b8);
            }
          }
          _eh_vector_destructor_iterator_(local_228,0x48,6,FUN_1400983f0);
          _eh_vector_destructor_iterator_(local_3d8,0x48,6,FUN_1400983f0);
          return;
        }
        if (DAT_14040b380 < 41.5385) {
          DAT_14040b37c = DAT_14040b37c - DAT_14040b378;
        }
        FUN_1400999a8("Error reading function packet, ignoring");
        _eh_vector_destructor_iterator_(local_3d8,0x48,6,FUN_1400983f0);
        return;
      }
      bVar26 = false;
      if (bVar1 == 3) {
        if (*(longlong *)(param_1 + 0x128) != 0) {
          if (*(int *)(param_2 + 4) != -1) {
            lVar14 = FUN_1400a6e70();
            lVar14 = FUN_1402564a0(lVar14 + 0x148,*(undefined4 *)(param_2 + 4));
            DAT_14040b380 = DAT_14040b380 + 4.0;
          }
          lVar18 = (longlong)
                   (*(int *)(param_2 + 0x30) * *(int *)(*(longlong *)(param_1 + 0x128) + 0x18) +
                   *(int *)(param_2 + 0x2c)) * 0x80 +
                   *(longlong *)(*(longlong *)(param_1 + 0x128) + 0x28);
          DAT_14040b380 = DAT_14040b380 + 231592.0;
          iVar8 = *(int *)(param_2 + 0x14);
          lVar15 = FUN_1400a20d8();
          puVar16 = (undefined4 *)((longlong)iVar8 * 0x378 + *(longlong *)(lVar15 + 8));
          local_4e0 = (int *)CONCAT44(local_4e0._4_4_,puVar16[1]);
          bVar26 = true;
          if (puVar16[1] == 0) {
            DAT_14040b380 = DAT_14040b380 + 4.0;
            if (lVar14 != 0) {
              FUN_1402457d4(lVar14,lVar18);
              DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
            }
          }
          else if ((lVar14 != 0) && (lVar14 == *(longlong *)(param_1 + 0x180))) {
            DAT_14040b37c = DAT_14040b37c + 0x4b;
            cVar3 = FUN_140272c24(puVar16);
            if ((cVar3 == '\0') &&
               ((*(float *)(param_2 + 0x28) == 0.0 &&
                (iVar8 = FUN_140289e74(param_1 + 0x1b0,*puVar16), iVar8 == 0)))) {
              DAT_14040b380 = DAT_14040b380 + 225784.0;
              lVar14 = FUN_1400a6e70();
              DAT_14040b380 = DAT_14040b380 + 8.0;
              FUN_1401a9860(param_1,(int)*(short *)(lVar14 + 0x1e0));
              FUN_1401bc720();
              if (DAT_14040b380 < 193.502) {
                DAT_14040b37c = DAT_14040b37c - DAT_14040b378;
              }
              FUN_1401b8224(0);
              FUN_1401b81d4();
            }
          }
          uVar4 = FUN_140292ca0(lVar18);
          DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
          local_4d0 = (longlong *)CONCAT44(local_4d0._4_4_,(uint)*(ushort *)(lVar18 + 6));
          cVar3 = FUN_14029a1c4(*(undefined8 *)(param_1 + 0x128),param_2);
          if (cVar3 != '\0') {
            if ((int)local_4e0 == 0) {
              uVar12 = (uint)local_4d0;
              if ((uint)local_4d0 == *(ushort *)(lVar18 + 6)) {
                uVar7 = FUN_140292ca0(lVar18);
                bVar26 = (uint)uVar4 != (uint)uVar7;
                uVar12 = (uint)uVar4;
              }
              lVar14 = FUN_1400a20d8();
              if (!bVar26) goto LAB_1401a7711;
              if (DAT_14040b380 < 129.612) {
                DAT_14040b37c = DAT_14040b37c - DAT_14040b378;
              }
              iVar8 = *(int *)((ulonglong)uVar12 * 0x378 + *(longlong *)(lVar14 + 8) + 8);
              local_4f8[0] = &local_4b0;
              local_4a0 = 0;
              local_4b0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
              local_498 = 0xf;
              if (iVar8 == 1) {
                FUN_140004e60(&local_4b0,"audio/punch_glass.wav",0x15);
              }
              else if (iVar8 == 2) {
                FUN_140004e60(&local_4b0,"audio/rock_destroy.wav",0x16);
              }
              else if (iVar8 == 3) {
                FUN_140004e60(&local_4b0,"audio/metal_destroy.wav",0x17);
              }
              else {
                FUN_140004e60(&local_4b0,"audio/wood_break.wav",0x14);
              }
            }
            else {
              cVar3 = FUN_1401ab618(param_1);
              local_4a0 = 0;
              local_4f8[0] = &local_4b0;
              if (cVar3 == '\0') {
                local_498 = 0;
                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                          (&local_4b0,false,0);
                FUN_140004e60(&local_4b0,"audio/tile_created.wav",0x16);
              }
              else {
                local_498 = 0xf;
                local_4b0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
                FUN_140004e60(&local_4b0,"audio/tree_plant.wav",0x14);
              }
            }
            uVar13 = FUN_14028f8e4(lVar18,&local_4e0);
            FUN_1401a8bf8(param_1,uVar13,&local_4b0);
          }
        }
LAB_1401a7711:
        if (*param_2 != 3) {
          return;
        }
        if (*(longlong *)(param_1 + 0x130) == 0) {
          return;
        }
        FUN_1402abe44();
        return;
      }
      if (bVar1 == 4) {
        DAT_14040b37c = DAT_14040b37c + 0x55;
        FUN_1402c47f4();
        FUN_1401e2a48(0,0,0);
        FUN_1401aa8b0(param_1,0);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        basic_string<char,std::char_traits<char>,std::allocator<char>_>
                  (&local_4b0,"ConsoleLogParent");
        uVar13 = FUN_140008a50();
        lVar14 = FUN_14001dc6c(uVar13,&local_4b0);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_4b0);
        if (lVar14 == 0) {
          return;
        }
        FUN_14020b35c();
        uVar13 = FUN_1401fb5b0();
        FUN_1400104c0(uVar13,0);
        DAT_14040b37c = DAT_14040b37c + 1;
        lVar14 = FUN_1400a6e88();
        *(uint *)(param_1 + 0x2b8) =
             (*(uint *)(*(longlong *)(lVar14 + 0xe8) + 0xd8) >> 1) + *(int *)(param_2 + 0x2c);
        DVar9 = GetTickCount();
        *(DWORD *)(param_1 + 700) = DVar9;
        *(undefined4 *)(param_1 + 0x2c0) = *(undefined4 *)(param_1 + 0x2b8);
        DVar9 = GetTickCount();
        DAT_14040b37c = DAT_14040b37c + 0x4c;
        FUN_1401abe4c(param_1,*(longlong *)(param_1 + 0x128) != 0);
        FUN_14015dfb4(*(longlong *)(param_1 + 0x130) + 0x1970);
        uVar13 = FUN_140285950(param_2);
        FUN_140299d74(*(undefined8 *)(param_1 + 0x128),uVar13,1);
        FUN_1402a958c(*(undefined8 *)(param_1 + 0x130));
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_4b0,"sendSkinColor");
        uVar13 = FUN_1400a6e18();
        piVar19 = (int *)FUN_1400a4594(uVar13,&local_4b0);
        if (*piVar19 == 0) {
          *piVar19 = 5;
          piVar19[4] = 0;
          if (*(longlong *)(piVar19 + 0x10) != 0) {
            FUN_14000b018(*(longlong *)(piVar19 + 0x10),piVar19);
          }
        }
        iVar8 = piVar19[4];
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_4b0);
        if (iVar8 != 0) {
          FUN_1401aa0b8(param_1);
          iVar8 = FUN_1402d3d58();
          if (iVar8 % 100 == 0x30) {
            DAT_14040b380 = DAT_14040b380 + (float)(int)DAT_14040b378;
          }
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>
                    (&local_4b0,"sendSkinColor");
          uVar13 = FUN_1400a6e18();
          puVar16 = (undefined4 *)FUN_1400a4594(uVar13,&local_4b0);
          *puVar16 = 5;
          puVar16[4] = 0;
          if (*(longlong *)(puVar16 + 0x10) != 0) {
            FUN_14000b018(*(longlong *)(puVar16 + 0x10),puVar16);
          }
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_4b0);
        }
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_4b0,"sendRoleSkin");
        uVar13 = FUN_1400a6e18();
        piVar19 = (int *)FUN_1400a4594(uVar13,&local_4b0);
        if (*piVar19 == 0) {
          *piVar19 = 5;
          piVar19[4] = 0;
          if (*(longlong *)(piVar19 + 0x10) != 0) {
            FUN_14000b018(*(longlong *)(piVar19 + 0x10),piVar19);
          }
        }
        iVar8 = piVar19[4];
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_4b0);
        if (iVar8 != 0) {
          FUN_1401aa268(param_1);
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_4b0,"sendRoleSkin")
          ;
          uVar13 = FUN_1400a6e18();
          puVar16 = (undefined4 *)FUN_1400a4594(uVar13,&local_4b0);
          *puVar16 = 5;
          puVar16[4] = 0;
          if (*(longlong *)(puVar16 + 0x10) != 0) {
            FUN_14000b018(*(longlong *)(puVar16 + 0x10),puVar16);
          }
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
          ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_4b0);
        }
        uVar13 = FUN_1400a2050();
        uVar10 = FUN_1400077e8(uVar13);
        iVar8 = FUN_140008a88(uVar10);
        *(int *)(param_1 + 0x204) = iVar8 + 0x1964;
        DVar11 = GetTickCount();
        sprintf(local_3d8,"Took %d ms to perform map load and processing",
                (ulonglong)(DVar11 - DVar9));
        FUN_1400999a8("%s - (%s, line %d)",local_3d8,"..\\source\\Component\\GameLogicComponent.cpp"
                      ,0x3e3);
        FUN_1400a6eb4();
        return;
      }
      if (bVar1 == 5) {
        lVar15 = *(longlong *)(param_1 + 0x128);
        if (lVar15 == 0) {
          return;
        }
        local_4e0 = (int *)((ulonglong)local_4e0._4_4_ << 0x20);
        lVar15 = (longlong)
                 (*(int *)(lVar15 + 0x18) * *(int *)(param_2 + 0x30) + *(int *)(param_2 + 0x2c)) *
                 0x80 + *(longlong *)(lVar15 + 0x28);
        local_4e7 = *(undefined1 *)(lVar15 + 0x30);
        local_4c0 = FUN_140292ca0(lVar15);
        local_4c8 = CONCAT62(local_4c8._2_6_,*(undefined2 *)(lVar15 + 6));
        if (DAT_14040b380 < 134.367) {
          DAT_14040b37c = DAT_14040b37c - DAT_14040b378;
        }
        iVar8 = -1;
        local_4d0 = (longlong *)CONCAT44(local_4d0._4_4_,0xffffffff);
        DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
        local_4e8 = false;
        lVar18 = *(longlong *)(lVar15 + 0x28);
        if ((lVar18 != 0) && (*(char *)(lVar18 + 8) == '=')) {
          if (*(longlong *)(lVar18 + 200) == 0) {
            local_4d0 = (longlong *)CONCAT44(local_4d0._4_4_,0xffffffff);
          }
          else {
            lVar17 = lVar14;
            if (*(char *)(lVar18 + 8) == '=') {
              lVar17 = *(longlong *)(lVar18 + 200);
            }
            local_4d0 = (longlong *)CONCAT44(local_4d0._4_4_,*(undefined4 *)(lVar17 + 0x18));
          }
          if ((*(char *)(lVar18 + 8) == '=') && (*(longlong *)(lVar18 + 200) != 0)) {
            lVar17 = lVar14;
            if (*(char *)(lVar18 + 8) == '=') {
              lVar17 = *(longlong *)(lVar18 + 200);
            }
            local_4e8 = 0 < *(int *)(lVar17 + 8);
          }
          else {
            local_4e8 = false;
          }
        }
        uVar13 = FUN_140285950(param_2);
        FUN_14028e2cc(lVar15,uVar13,&local_4e0,0);
        if (DAT_14040b380 < 99.1487) {
          DAT_14040b37c = DAT_14040b37c - DAT_14040b378;
        }
        sVar6 = FUN_140292ca0(lVar15);
        if ((local_4c0 == sVar6) && ((short)local_4c8 == *(short *)(lVar15 + 6))) {
          *(undefined1 *)(lVar15 + 0x30) = local_4e7;
        }
        sVar6 = FUN_140292ca0(lVar15);
        if (sVar6 == 0xbba) {
          FUN_14015e244(*(longlong *)(param_1 + 0x130) + 0x1970,*(undefined1 *)(lVar15 + 10),
                        *(undefined1 *)(lVar15 + 0xb));
        }
        uVar5 = FUN_140292ca0(lVar15);
        uVar13 = FUN_1400a20d8();
        lVar18 = FUN_1402788a8(uVar13,uVar5);
        if (*(int *)(lVar18 + 4) == 0x71) {
          FUN_1401a09a0(*(longlong *)(param_1 + 0x130) + 0x2448,lVar15);
        }
        if ((*(longlong *)(lVar15 + 0x28) != 0) &&
           (*(char *)(*(longlong *)(lVar15 + 0x28) + 8) == '=')) {
          DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
          lVar18 = *(longlong *)(lVar15 + 0x28);
          if (*(char *)(lVar18 + 8) == '=') {
            if (*(longlong *)(lVar18 + 200) != 0) {
              lVar17 = lVar14;
              if (*(char *)(lVar18 + 8) == '=') {
                lVar17 = *(longlong *)(lVar18 + 200);
              }
              iVar8 = *(int *)(lVar17 + 0x18);
            }
            if ((*(char *)(lVar18 + 8) == '=') && (*(longlong *)(lVar18 + 200) != 0)) {
              if (*(char *)(lVar18 + 8) == '=') {
                lVar14 = *(longlong *)(lVar18 + 200);
              }
              bVar26 = 0 < *(int *)(lVar14 + 8);
            }
          }
          if (bVar26 != local_4e8) {
            FUN_14015e244(*(longlong *)(param_1 + 0x130) + 0x1970,*(undefined1 *)(lVar15 + 10),
                          *(undefined1 *)(lVar15 + 0xb));
          }
          if ((((uint)local_4d0 != iVar8) && (iVar8 != 0)) &&
             (puVar16 = (undefined4 *)
                        FUN_14015e5e8(*(longlong *)(param_1 + 0x130) + 0x1970,
                                      *(undefined1 *)(lVar15 + 10),*(undefined1 *)(lVar15 + 0xb)),
             puVar16 != (undefined4 *)0x0)) {
            FUN_14015dadc(puVar16);
            _eh_vector_constructor_iterator_
                      (local_3d8,0x48,6,(_func_void_void_ptr *)&LAB_14000a508,FUN_1400983f0);
            local_3d8[0] = '\x05';
            local_3d8[1] = '\0';
            local_3d8[2] = '\0';
            local_3d8[3] = '\0';
            local_3c8 = 0x2e;
            if (local_398 != 0) {
              FUN_14000b018(local_398,local_3d8);
            }
            local_390[0] = 3;
            local_380 = *puVar16;
            local_37c = puVar16[1];
            if (local_350 != 0) {
              FUN_14000b018(local_350,local_390);
            }
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            basic_string<char,std::char_traits<char>,std::allocator<char>_>
                      (&local_4b0,"OnParticleEffect");
            FUN_1400068b8();
            uVar13 = FUN_1400a2098();
            FUN_140067acc(uVar13,param_1,0,&local_4b0);
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
            ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_4b0);
            _eh_vector_destructor_iterator_(local_3d8,0x48,6,FUN_1400983f0);
          }
        }
        FUN_1402a041c(*(longlong *)(param_1 + 0x128) + 0x10,*(undefined2 *)(param_2 + 0x2c),
                      *(undefined2 *)(param_2 + 0x30),1);
        return;
      }
      if (bVar1 == 6) {
        if (*(longlong *)(param_1 + 0x128) == 0) {
          return;
        }
        local_4c8 = local_4c8 & 0xffffffff00000000;
        lVar14 = FUN_140285950(param_2);
        while( true ) {
          iVar2 = (int)local_4c8;
          iVar8 = *(int *)((int)local_4c8 + lVar14);
          iVar24 = (int)local_4c8 + 4;
          local_4c8 = CONCAT44(local_4c8._4_4_,iVar24);
          if (iVar8 == -1) break;
          iVar24 = *(int *)(iVar24 + lVar14);
          local_4d0 = (longlong *)CONCAT44(local_4d0._4_4_,iVar24);
          local_4c8 = CONCAT44(local_4c8._4_4_,iVar2 + 8);
          FUN_14028e2cc((longlong)(*(int *)(*(longlong *)(param_1 + 0x128) + 0x18) * iVar24 + iVar8)
                        * 0x80 + *(longlong *)(*(longlong *)(param_1 + 0x128) + 0x28),lVar14,
                        &local_4c8,0);
          uVar5 = FUN_140292ca0((longlong)
                                (int)(*(int *)(*(longlong *)(param_1 + 0x128) + 0x18) *
                                      (uint)local_4d0 + iVar8) * 0x80 +
                                *(longlong *)(*(longlong *)(param_1 + 0x128) + 0x28));
          cVar3 = FUN_14027beb4(uVar5);
          if (cVar3 != '\0') {
            FUN_14015e244(*(longlong *)(param_1 + 0x130) + 0x1970,iVar8,
                          (ulonglong)local_4d0 & 0xffffffff);
          }
        }
        FUN_1402a0374(*(longlong *)(param_1 + 0x128) + 0x10);
        return;
      }
      if (bVar1 != 8) {
        return;
      }
      if (*(longlong *)(param_1 + 0x128) == 0) {
        return;
      }
      local_4d0 = (longlong *)0x0;
      if (*(int *)(param_2 + 4) != -1) {
        lVar14 = FUN_1400a6e70();
        local_4d0 = (longlong *)FUN_1402564a0(lVar14 + 0x148,*(undefined4 *)(param_2 + 4));
      }
      plVar20 = local_4d0;
      cVar3 = FUN_14029a1c4(*(undefined8 *)(param_1 + 0x128),param_2);
      if (cVar3 == '\0') {
        return;
      }
      lVar14 = (longlong)
               (*(int *)(*(longlong *)(param_1 + 0x128) + 0x18) * *(int *)(param_2 + 0x30) +
               *(int *)(param_2 + 0x2c)) * 0x80 +
               *(longlong *)(*(longlong *)(param_1 + 0x128) + 0x28);
      if (plVar20 == (longlong *)0x0) {
        return;
      }
      iVar8 = FUN_1402d3d58();
      if (iVar8 % 100 == 0x44) {
        DAT_14040b380 = DAT_14040b380 + (float)(int)DAT_14040b378;
      }
      DAT_14040b37c = DAT_14040b37c + 1;
      if (*(short *)(lVar14 + 4) == 0) {
        uVar4 = *(ushort *)(lVar14 + 6);
        lVar15 = FUN_1400a20d8();
        local_4e0 = (int *)((ulonglong)uVar4 * 0x378 + *(longlong *)(lVar15 + 8));
      }
      else {
        uVar4 = FUN_140292ca0(lVar14);
        lVar15 = FUN_1400a20d8();
        local_4e0 = (int *)((ulonglong)uVar4 * 0x378 + *(longlong *)(lVar15 + 8));
        DAT_14040b37c = DAT_14040b37c + 1;
      }
      if (local_4e0 != (int *)0x0) {
        if ((*local_4e0 == 0x18fe) && ((*(byte *)(lVar14 + 8) >> 6 & 1) != 0)) {
          DAT_14040b380 = DAT_14040b380 + 0.0;
          DAT_14040b37c = DAT_14040b37c + 1;
          local_4f8[0] = &local_4b0;
          local_498 = 0xf;
          local_4a0 = 0;
          local_4b0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
          FUN_140004e60(&local_4b0,"audio/blorb.wav",0xf);
          uVar13 = FUN_14028f920(lVar14,&local_4c8);
          FUN_1401a8bf8(param_1,uVar13,&local_4b0);
          DAT_14040b37c = DAT_14040b37c + 0x41;
          lVar15 = 10;
          do {
            lVar18 = *(longlong *)(param_1 + 0x130);
            puVar16 = (undefined4 *)FUN_14028f920(lVar14,local_4f8);
            FUN_14008c478();
            FUN_14008c478();
            lVar17 = FUN_14028f920(lVar14,&local_4c8);
            FUN_14019a410(lVar18 + 200,0xff,*puVar16,*(undefined4 *)(lVar17 + 4));
            lVar15 = lVar15 + -1;
          } while (lVar15 != 0);
        }
        iVar8 = local_4e0[1];
        if (iVar8 == 0xb) {
LAB_1401a6aa8:
          if ((*(byte *)(lVar14 + 8) >> 6 & 1) != 0) {
            return;
          }
        }
        else {
          if ((iVar8 != 0xc) && (iVar8 != 0x17)) {
            if (iVar8 == 0x26) goto LAB_1401a6aa8;
            if (iVar8 != 0x7a) {
              DAT_14040b380 = DAT_14040b380 + 278633.0;
              goto LAB_1401a6ab8;
            }
          }
          if (*(byte *)(lVar14 + 0x30) < 8) {
            if (DAT_14040b380 < 43.5184) {
              DAT_14040b37c = DAT_14040b37c - DAT_14040b378;
            }
            local_4f8[0] = &local_4b0;
            local_498 = 0xf;
            local_4a0 = 0;
            local_4b0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
            FUN_140004e60(&local_4b0,"audio/switch.wav",0x10);
            goto LAB_1401a6bd2;
          }
        }
      }
LAB_1401a6ab8:
      piVar19 = local_4e0;
      FUN_1402457e8(local_4d0,lVar14);
      DAT_14040b380 = DAT_14040b380 + 9.0;
      if (piVar19 == (int *)0x0) {
        return;
      }
      iVar8 = piVar19[2];
      local_4f8[0] = &local_4b0;
      local_498 = 0xf;
      local_4a0 = 0;
      local_4b0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      if (iVar8 == 1) {
        FUN_140004e60(&local_4b0,"audio/glass_hit.wav",0x13);
      }
      else {
        if (iVar8 == 2) {
          FUN_140004e60(&local_4b0,"audio/rock_hit.wav",0x12);
          uVar13 = FUN_14028f8e4(lVar14,&local_4e0);
          FUN_1401a8bf8(param_1,uVar13,&local_4b0);
LAB_1401a79e7:
          DAT_14040b37c = DAT_14040b37c + 1;
          return;
        }
        if (iVar8 == 3) {
          FUN_140004e60(&local_4b0,"audio/metal_hit.wav",0x13);
          uVar13 = FUN_14028f8e4(lVar14,&local_4e0);
          FUN_1401a8bf8(param_1,uVar13,&local_4b0);
          if (175.622 <= DAT_14040b380) {
            return;
          }
          DAT_14040b37c = DAT_14040b37c - DAT_14040b378;
          return;
        }
        FUN_140004e60(&local_4b0,"audio/wood_damage.wav",0x15);
      }
LAB_1401a6bd2:
      uVar13 = FUN_14028f8e4(lVar14,&local_4e0);
      FUN_1401a8bf8(param_1,uVar13,&local_4b0);
      return;
    }
    if (bVar1 == 0xc) {
      lVar14 = *(longlong *)(param_1 + 0x128);
      if (lVar14 == 0) {
        return;
      }
      lVar14 = (longlong)
               (*(int *)(lVar14 + 0x18) * *(int *)(param_2 + 0x30) + *(int *)(param_2 + 0x2c)) *
               0x80 + *(longlong *)(lVar14 + 0x28);
      if (*(int *)(param_2 + 8) == 1) {
        if (DAT_14040b380 < 87.4518) {
          DAT_14040b37c = DAT_14040b37c - DAT_14040b378;
        }
        local_4f8[0] = local_490;
        uVar13 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                 basic_string<char,std::char_traits<char>,std::allocator<char>_>
                           (local_490,"audio/wood_damage.wav");
        uVar21 = FUN_14028f8e4(lVar14,&local_4e0);
        FUN_1401a8bf8(param_1,uVar21,uVar13);
      }
      else if (*(int *)(param_2 + 8) == -1) {
        lVar15 = FUN_1400a6e70();
        lVar15 = FUN_1402564a0(lVar15 + 0x148,*(undefined4 *)(param_2 + 4));
        if (lVar15 != 0) {
          FUN_140245820(lVar15,lVar14);
        }
      }
      cVar3 = FUN_14029a1c4(*(undefined8 *)(param_1 + 0x128),param_2);
      if (cVar3 != '\0') {
        return;
      }
      DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
      FUN_1400999a8("Error handling tree state change");
      return;
    }
    if (bVar1 == 0xd) {
      if (*(longlong *)(param_1 + 0x128) == 0) {
        return;
      }
      if (param_2[2] == 0) {
        iVar8 = FUN_1402d3d58();
        if (iVar8 % 100 == 1) {
          DAT_14040b380 = DAT_14040b380 + (float)(int)DAT_14040b378;
        }
        iVar8 = *(int *)(param_1 + 0x1d8);
        FUN_140289cac(param_1 + 0x1b0,*(undefined4 *)(param_2 + 0x14),param_2[3],0);
        uVar13 = FUN_1400a20d8();
        lVar14 = FUN_1402788a8(uVar13,*(undefined4 *)(param_2 + 0x14));
        if (*(int *)(lVar14 + 4) == 0x70) {
          FUN_14028a300(param_1 + 0x1b0,1,*(undefined4 *)(param_2 + 0x14));
          FUN_1401a9860(param_1,*(undefined4 *)(param_2 + 0x14));
          uVar13 = FUN_1401b8214();
          FUN_1401b6dbc(uVar13,*(undefined4 *)(param_2 + 0x14));
        }
        if (iVar8 == *(int *)(param_1 + 0x1d8)) {
          return;
        }
      }
      else {
        iVar8 = FUN_140289e74(param_1 + 0x1b0,*(undefined4 *)(param_2 + 0x14),param_2[2]);
        if (iVar8 != 0) {
          return;
        }
        iVar8 = FUN_1402d3d58();
        if (iVar8 % 100 == 0x3f) {
          DAT_14040b380 = DAT_14040b380 + (float)(int)DAT_14040b378;
        }
      }
    }
    else {
      if (bVar1 != 0xe) {
        if (bVar1 == 0xf) {
          if (*(longlong *)(param_1 + 0x128) == 0) {
            return;
          }
          DAT_14040b37c = DAT_14040b37c + 0x31;
          FUN_14029a1c4(*(undefined8 *)(param_1 + 0x128),param_2);
          DAT_14040b380 = DAT_14040b380 + 275027.0;
          return;
        }
        if (bVar1 != 0x10) {
          if (bVar1 != 0x11) {
            return;
          }
          lVar14 = FUN_1400a6e18();
          uVar12 = (uint)param_2[3];
          if (0x2b < *(int *)(lVar14 + 0x1358)) {
            DAT_14040b380 = DAT_14040b380 + 81448.5;
            uVar12 = (uint)(longlong)*(float *)(param_2 + 0x24);
          }
          local_4f8[0] = *(basic_string<char,std::char_traits<char>,std::allocator<char>_> **)
                          (param_2 + 0x18);
          FUN_1401af2fc(param_1,uVar12,local_4f8,*(undefined4 *)(param_2 + 0x28));
          return;
        }
        uVar13 = FUN_140285950(param_2);
        uVar21 = FUN_1400a20d8();
        FUN_1402795a4(uVar21,uVar13,1);
        DAT_14040b380 = DAT_14040b380 + 264957.0;
        uVar13 = FUN_1400a20d8();
        FUN_14027b74c(uVar13);
        local_4f8[0] = local_490;
        uVar13 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                 basic_string<char,std::char_traits<char>,std::allocator<char>_>
                           (local_490,"items.dat");
        uVar21 = FUN_1400a6e18();
        FUN_1400a5a88(uVar21,&local_4b0,uVar13);
        pbVar22 = &local_4b0;
        if (0xf < local_498) {
          pbVar22 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                    CONCAT71(uStack_4af,local_4b0);
        }
        _File = (FILE *)FUN_1402d23f0(pbVar22,&DAT_14034a6fc);
        if (_File == (FILE *)0x0) {
          pbVar22 = &local_4b0;
          if (0xf < local_498) {
            pbVar22 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                      CONCAT71(uStack_4af,local_4b0);
          }
          FUN_14020a070("Error writing %s. Out of storage space? Who knows what\'s going to happen now!"
                        ,pbVar22);
          lVar14 = FUN_1400a6e18();
          FUN_1401c87c8(*(undefined8 *)(lVar14 + 0x1010),0);
          DAT_14040b37c = DAT_14040b37c + 1;
        }
        else {
          uVar12 = *(uint *)(param_2 + 0x34);
          _Str = (void *)FUN_140285950(param_2);
          fwrite(_Str,(ulonglong)uVar12,1,_File);
          DAT_14040b37c = DAT_14040b37c + 0x24;
          fclose(_File);
          FUN_1402c4d2c();
        }
        goto LAB_1401a7ba3;
      }
      lVar14 = 0;
      if (*(longlong *)(param_1 + 0x128) == 0) {
        return;
      }
      bVar26 = false;
      if (((*(int *)(param_2 + 4) + 0x80000000U & 0x80000000) != 0) ||
         (iVar8 = DAT_14040b37c, *(int *)(param_2 + 4) == -2)) {
        DAT_14040b380 = DAT_14040b380 + 6.0;
        lVar14 = FUN_14029e880(*(longlong *)(param_1 + 0x128) + 0x48,*(undefined4 *)(param_2 + 0x14)
                              );
        iVar8 = DAT_14040b37c + 0x2c;
        if (lVar14 == 0) {
          DAT_14040b37c = DAT_14040b37c + 0x65;
          FUN_1400999a8("Bad object change request: %d",*(undefined4 *)(param_2 + 0x14));
          return;
        }
      }
      DAT_14040b37c = iVar8;
      if (*(longlong *)(param_1 + 0x180) != 0) {
        if (*(int *)(param_2 + 4) == *(int *)(*(longlong *)(param_1 + 0x180) + 0x48)) {
          local_4f8[0] = *(basic_string<char,std::char_traits<char>,std::allocator<char>_> **)
                          (lVar14 + 8);
          lVar15 = FUN_1400a6e70();
          FUN_1401c4448(lVar15 + 0x208,*(undefined2 *)(lVar14 + 0x10),*(undefined1 *)(lVar14 + 0x12)
                        ,local_4f8);
          bVar26 = false;
          if (*(short *)(lVar14 + 0x10) == 0x70) {
            bVar1 = *(byte *)(lVar14 + 0x12);
            lVar15 = FUN_1400a6e70();
            *(int *)(lVar15 + 0x1f8) = *(int *)(lVar15 + 0x1f8) + (uint)bVar1;
            DAT_14040b380 = DAT_14040b380 + 178303.0;
            *(int *)(lVar15 + 0x1fc) = *(int *)(lVar15 + 0x1fc) + (uint)bVar1;
          }
          else {
            lVar15 = param_1 + 0x1b0;
            iVar8 = FUN_140289f08(lVar15,*(undefined2 *)(lVar14 + 0x10));
            if ((iVar8 == 0) && (bVar26 = true, DAT_14040b380 < 81.5669)) {
              DAT_14040b37c = DAT_14040b37c - DAT_14040b378;
            }
            FUN_140289cac(lVar15,*(undefined2 *)(lVar14 + 0x10),*(undefined1 *)(lVar14 + 0x12),0);
            if (bVar26) {
              FUN_140289ff4(lVar15);
            }
          }
          FUN_140289988(param_1 + 0x1b0,*(undefined2 *)(lVar14 + 0x10));
        }
        else {
          lVar15 = FUN_1400a6e70();
          lVar15 = FUN_1402564a0(lVar15 + 0x148,*(undefined4 *)(param_2 + 4));
          DAT_14040b37c = DAT_14040b37c + 0x24;
          if (lVar15 != 0) {
            local_4f8[0] = *(basic_string<char,std::char_traits<char>,std::allocator<char>_> **)
                            (lVar14 + 8);
            lVar15 = FUN_1400a6e70();
            FUN_1401c4728(lVar15 + 0x208,*(undefined2 *)(lVar14 + 0x10),
                          *(undefined1 *)(lVar14 + 0x12),local_4f8);
          }
        }
      }
      if ((*(int *)(param_2 + 4) + 3U & 0xfffffffd) == 0) {
        uVar13 = FUN_1400a2050();
        uVar10 = FUN_1400077e8(uVar13);
        uVar12 = FUN_140008a88(uVar10);
        if (DAT_14040b388 < uVar12) {
          uVar13 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                   basic_string<char,std::char_traits<char>,std::allocator<char>_>
                             (local_490,"audio/object_spawn2.wav");
          local_4f8[0] = *(basic_string<char,std::char_traits<char>,std::allocator<char>_> **)
                          (param_2 + 0x18);
          FUN_1401a8bf8(param_1,local_4f8,uVar13);
          uVar13 = FUN_1400a2050();
          uVar10 = FUN_1400077e8(uVar13);
          iVar8 = FUN_140008a88(uVar10);
          DAT_14040b388 = iVar8 + 0x96;
          DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
        }
      }
      if ((*(int *)(param_2 + 8) != -1) && (*(int *)(param_2 + 4) != -3)) {
        local_4f8[0] = *(basic_string<char,std::char_traits<char>,std::allocator<char>_> **)
                        (param_2 + 0x18);
        lVar14 = FUN_1400a6e70();
        FUN_1401c4c4c(lVar14 + 0x208,*(undefined4 *)(param_2 + 0x14),(int)*(float *)(param_2 + 0x10)
                      ,*(undefined4 *)(param_2 + 8));
      }
      FUN_14029a1c4(*(undefined8 *)(param_1 + 0x128),param_2);
      if (DAT_14040b380 < 83.5892) {
        DAT_14040b37c = DAT_14040b37c - DAT_14040b378;
      }
      if (!bVar26) {
        return;
      }
      DAT_14040b37c = DAT_14040b37c + 0x1b;
    }
    FUN_1401b81d4();
  }
  else {
    if (0x20 < bVar1) {
      if (bVar1 == 0x21) {
        FUN_1401b3604(param_1,param_2);
        return;
      }
      if (bVar1 == 0x22) {
        FUN_1401b38f0(param_1,param_2);
        return;
      }
      if (bVar1 == 0x23) {
        FUN_1401b3ba0(param_1,param_2);
        return;
      }
      if (bVar1 != 0x24) {
        if (bVar1 == 0x25) {
          FUN_1401b3d90(param_1,param_2);
          return;
        }
        if (bVar1 != 0x26) {
          return;
        }
        FUN_1401b3e1c(param_1,param_2);
        return;
      }
      local_4f8[0] = *(basic_string<char,std::char_traits<char>,std::allocator<char>_> **)
                      (param_2 + 0x18);
      FUN_1401af4d0(param_1,param_2[3],local_4f8,*(undefined4 *)(param_2 + 0x28));
      return;
    }
    if (bVar1 == 0x20) {
      FUN_1401b2b68(param_1,param_2);
      return;
    }
    if (bVar1 == 0x13) {
      local_4f8[0] = *(basic_string<char,std::char_traits<char>,std::allocator<char>_> **)
                      (param_2 + 0x18);
      local_4e0 = *(int **)(param_2 + 0x20);
      FUN_1401afaf8(param_1,param_2[3],*(undefined4 *)(param_2 + 0x2c),
                    *(undefined4 *)(param_2 + 0x30));
      return;
    }
    if (bVar1 == 0x14) {
      lVar14 = FUN_1400a6e70();
      lVar14 = FUN_1402564a0(lVar14 + 0x148,*(undefined4 *)(param_2 + 4));
      DAT_14040b380 = DAT_14040b380 + 232201.0;
      if (lVar14 == 0) {
        return;
      }
      DAT_14040b37c = DAT_14040b37c + 0x46;
      FUN_1402468c8(lVar14,param_2);
      return;
    }
    if (bVar1 == 0x16) {
      DAT_14040b37c = DAT_14040b37c + 2;
      FUN_1402cbb80(local_470,0,0x38);
      local_470[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x15;
      uVar13 = FUN_1400a2050();
      uVar10 = FUN_1400077e8(uVar13);
      local_45c = FUN_140008a88(uVar10);
      local_458 = FUN_1401aa994(param_1);
      local_454 = (float)(*(int *)(param_1 + 0x230) + 2) * 32.0;
      local_46c = 0;
      puVar23 = (undefined8 *)FUN_140031558(local_438,*(undefined4 *)(param_2 + 0x14));
      if (0xf < (ulonglong)puVar23[3]) {
        puVar23 = (undefined8 *)*puVar23;
      }
      local_468 = FUN_14008c084(puVar23,0);
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_438);
      DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
      lVar14 = *(longlong *)(param_1 + 0x180);
      if (lVar14 != 0) {
        if (0 < *(int *)(lVar14 + 0x308)) {
          local_46d = *(undefined1 *)(lVar14 + 0x308);
        }
        local_450 = *(float *)(lVar14 + 0x250) - *(float *)(lVar14 + 0x25c) * 0.5;
        local_44c = *(float *)(lVar14 + 0x270) - *(float *)(lVar14 + 0x27c) * 0.5;
        local_46c = *(undefined4 *)(lVar14 + 0x230);
        local_46e = *(undefined1 *)(lVar14 + 0x180);
      }
      FUN_1400a6e18();
      FUN_14028569c(4,local_470,0x38,0);
      return;
    }
    if (bVar1 != 0x1b) {
      if (bVar1 == 0x1c) {
        FUN_1401b152c(param_1,param_2);
        return;
      }
      if (bVar1 != 0x1d) {
        if (bVar1 != 0x1f) {
          return;
        }
        FUN_1401b2ad0(param_1,param_2);
        return;
      }
      DAT_14040b380 = DAT_14040b380 + 246129.0;
      lVar14 = FUN_1400a6e70();
      pbVar22 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                FUN_1402564a0(lVar14 + 0x148,*(undefined4 *)(param_2 + 4));
      if (pbVar22 == (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)0x0) {
        return;
      }
      local_4f8[0] = pbVar22;
      _eh_vector_constructor_iterator_
                (local_3d8,0x48,6,(_func_void_void_ptr *)&LAB_14000a508,FUN_1400983f0);
      local_3d8[0] = '\x03';
      local_3d8[1] = '\0';
      local_3d8[2] = '\0';
      local_3d8[3] = '\0';
      local_3c8 = *(undefined4 *)(param_2 + 0x18);
      local_3c4 = *(undefined4 *)(param_2 + 0x1c);
      if (local_398 != 0) {
        FUN_14000b018(local_398,local_3d8);
      }
      FUN_140243b90(pbVar22,local_3d8);
      if (*(longlong *)(local_4f8[0] + 0x1c8) == 0) {
        local_4d0 = &local_398;
        local_4c8 = 6;
        do {
          *(undefined4 *)(local_4d0 + -8) = 0;
          local_4e0 = (int *)*local_4d0;
          if (local_4e0 != (int *)0x0) {
            FUN_140086514((longlong)local_4e0 + 0x10);
            FUN_140085f7c(local_4e0);
            FUN_1402c8cd4(local_4e0,0x28);
            *local_4d0 = 0;
          }
          local_4d0 = local_4d0 + 9;
          local_4c8 = local_4c8 - 1;
        } while (local_4c8 != 0);
        local_3d8[0] = '\x01';
        local_3d8[1] = '\0';
        local_3d8[2] = '\0';
        local_3d8[3] = '\0';
        local_3c8 = 0x461c4000;
        if (local_398 != 0) {
          FUN_14000b018(local_398,local_3d8);
        }
        local_390[0] = 5;
        local_380 = 1000;
        if (local_350 != 0) {
          FUN_14000b018(local_350,local_390);
        }
        FUN_1401a9168(param_1,local_3d8);
      }
      local_4d0 = &local_398;
      local_4c8 = 6;
      do {
        *(undefined4 *)(local_4d0 + -8) = 0;
        local_4e0 = (int *)*local_4d0;
        if (local_4e0 != (int *)0x0) {
          FUN_140086514((longlong)local_4e0 + 0x10);
          FUN_140085f7c(local_4e0);
          FUN_1402c8cd4(local_4e0,0x28);
          *local_4d0 = 0;
        }
        local_4d0 = local_4d0 + 9;
        local_4c8 = local_4c8 - 1;
      } while (local_4c8 != 0);
      if (DAT_14040b380 < 106.491) {
        DAT_14040b37c = DAT_14040b37c - DAT_14040b378;
      }
      local_3d8[0] = '\x05';
      local_3d8[1] = '\0';
      local_3d8[2] = '\0';
      local_3d8[3] = '\0';
      local_3c8 = 0;
      if (local_398 != 0) {
        FUN_14000b018(local_398,local_3d8);
      }
      FUN_14024704c(local_4f8[0],local_3d8);
      if (*(int *)(param_2 + 0x14) == 0) {
        uVar13 = 0x13;
        pcVar25 = "audio/door_open.wav";
      }
      else {
        if (*(int *)(param_2 + 0x14) != 1) goto LAB_1401a84a7;
        uVar13 = 0x12;
        pcVar25 = "audio/teleport.wav";
      }
      local_498 = 0xf;
      local_4a0 = 0;
      local_4b0 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(&local_4b0,pcVar25,uVar13);
      local_4f8[0] = *(basic_string<char,std::char_traits<char>,std::allocator<char>_> **)
                      (param_2 + 0x18);
      FUN_1401a8bf8(param_1,local_4f8,&local_4b0);
LAB_1401a84a7:
      _eh_vector_destructor_iterator_(local_3d8,0x48,6,FUN_1400983f0);
      return;
    }
    DAT_14040b37c = DAT_14040b37c + 0xd;
    if (*(int *)(param_2 + 4) == -1) {
      return;
    }
    lVar14 = FUN_1400a6e70();
    lVar14 = FUN_1402564a0(lVar14 + 0x148);
    if (lVar14 == 0) {
      return;
    }
    *(byte *)(lVar14 + 0x31d) = param_2[0x2c];
    FUN_140246f48(lVar14);
    *(undefined1 *)(lVar14 + 0x31e) = 0xff;
    local_4a0 = 0;
    local_498 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_4b0,false,0);
    iVar8 = *(int *)(param_2 + 0x2c);
    if (iVar8 < 4) {
      if (*(longlong *)(param_1 + 0x180) == lVar14) {
        uVar13 = FUN_140270eb8(local_3f8,iVar8,1);
        uVar13 = FUN_1400118c4(local_418,"You joined the ",uVar13);
        uVar13 = FUN_1400313b0(local_490,uVar13,&DAT_14034a714);
        FID_conflict_operator_(&local_4b0,uVar13);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_490);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_418);
        pbVar22 = local_3f8;
      }
      else {
        uVar13 = FUN_140270eb8(local_438,iVar8,1);
        uVar21 = FUN_1401b58a8(lVar14,local_470);
        uVar21 = FUN_1400313b0(local_490,uVar21," joined the ");
        uVar13 = FUN_14006b57c(local_418,uVar21,uVar13);
        uVar13 = FUN_1400313b0(local_3f8,uVar13,&DAT_14034a72c);
        FID_conflict_operator_(&local_4b0,uVar13);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_3f8);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_418);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_490);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_470);
        pbVar22 = local_438;
      }
LAB_1401a8695:
      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(pbVar22);
    }
    else {
      if (*(longlong *)(param_1 + 0x180) != lVar14) {
        uVar13 = FUN_1401b58a8(lVar14,local_470);
        uVar13 = FUN_1400313b0(local_438,uVar13," joined the game!");
        FID_conflict_operator_(&local_4b0,uVar13);
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_438);
        pbVar22 = local_470;
        goto LAB_1401a8695;
      }
      FUN_140004e60(&local_4b0,"You joined the game!",0x14);
    }
    pbVar22 = &local_4b0;
    if (0xf < local_498) {
      pbVar22 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT71(uStack_4af,local_4b0);
    }
    uVar13 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
             basic_string<char,std::char_traits<char>,std::allocator<char>_>
                       (local_438,(char *)pbVar22);
    FUN_14020a198(uVar13);
LAB_1401a7ba3:
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_4b0);
  }
  return;
}
