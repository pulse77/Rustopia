/* Excerpt from retained windows-cursor-interaction.json, function1401bb140.
   Source decompilation lines511-585. Windows2.994; static evidence. */
          }
          else {
            DAT_14040b3cc = DAT_14040b3cc - ((int)DAT_14040b3c8 + (int)DAT_14040b3d0);
            uVar11 = FUN_1400a6e70();
            cVar7 = FUN_1401ab618(uVar11);
            if ((cVar7 == '\0') ||
               ((cVar7 = FUN_14028f024(lVar12), cVar7 == '\0' &&
                (sVar9 = FUN_140292ca0(lVar12), sVar9 != 0x262)))) {
              uVar2 = piVar19[1];
              if (((uVar2 < 0x26) && ((0x2000100100U >> ((longlong)(int)uVar2 & 0x3fU) & 1) != 0))
                 || ((uVar2 == 0x6b || (uVar2 == 0x81)))) {
                cVar7 = FUN_1401bc6c8(param_1);
                if (cVar7 == '\0') {
                  DAT_14040b3d0 = DAT_14040b3d0 + 215893.0;
                  bVar4 = false;
                  if (DAT_14040b3d0 < 6.04074) {
                    DAT_14040b3cc = DAT_14040b3cc - DAT_14040b3c8;
                  }
                }
                if (piVar19[1] == 8) {
                  lVar13 = FUN_1400a6e70();
                  cVar7 = FUN_14029a7e4(*(undefined8 *)(lVar13 + 0x128));
                  if (cVar7 != '\0') {
                    uVar11 = FUN_1400a6e70();
                    lVar13 = FUN_1401a9618(uVar11);
                    if (((*(char *)(lVar13 + 0x221) == '\0') && (*(char *)(lVar13 + 0x222) == '\0'))
                       || ((*(byte *)(lVar13 + 0x230) & 1) == 0)) {
                      DAT_14040b3cc = DAT_14040b3cc + 1;
                      plVar15 = (longlong *)FUN_1400a20b8();
                      local_60 = 0;
                      local_58 = 0;
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                 &local_70,false,0);
                      FUN_140004e60(&local_70,"audio/cant_place_tile.wav");
                      local_d0 = local_d0 & 0xffffff00;
                      local_d8 = 1;
                      (**(code **)(*plVar15 + 0x18))(plVar15,&local_70,0,0);
                      local_60 = 0;
                      local_58 = 0;
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                 &local_70,false,0);
                      FUN_140004e60(&local_70,"(Not allowed to use consumables here!)",0x26);
                      lVar13 = FUN_1400a6e70();
                      local_c8 = 0;
                      local_d0 = 2;
                      local_d8 = 1;
                      FUN_1402a3dc8(lVar13 + 0x188,lVar12,&local_70,0);
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                 &local_70);
                      goto LAB_1401bc1c3;
                    }
                  }
                }
              }
              goto LAB_1401bc1c6;
            }
            cVar7 = FUN_1401bc688(param_1);
            if (cVar7 != '\0') goto LAB_1401bc1a6;
          }
        }
        else {
          if (DAT_14040b3d0 < 113.439) {
            DAT_14040b3cc = DAT_14040b3cc - DAT_14040b3c8;
          }
          if (*(ushort *)(lVar12 + 6) != uVar18) {
            DAT_14040b3d0 = DAT_14040b3d0 + 9.0;
            cVar7 = FUN_1401bc688(param_1);
            if (cVar7 != '\0') {
              uVar11 = FUN_1400a6e70();
              uVar11 = FUN_1401a9618(uVar11);
              FUN_140244d94(uVar11,lVar12,uVar18);
