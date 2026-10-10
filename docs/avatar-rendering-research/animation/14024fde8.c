
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14024fde8(longlong param_1,longlong param_2)

{
  ulonglong uVar1;
  int iVar2;
  undefined1 *puVar3;
  undefined1 *puVar4;
  ulonglong uVar5;
  size_t sVar6;
  undefined1 auStack_88 [32];
  undefined8 local_68;
  undefined1 local_60;
  undefined7 uStack_5f;
  ulonglong local_50;
  ulonglong local_48;
  ulonglong local_40;
  
  local_68 = 0xfffffffffffffffe;
  local_40 = DAT_1403fff60 ^ (ulonglong)auStack_88;
  local_48 = 0xf;
  local_50 = 0;
  local_60 = 0;
  FUN_140004d38(&local_60,param_2 + 0x20,0,0xffffffffffffffff);
  uVar5 = local_48;
  uVar1 = local_50;
  puVar4 = (undefined1 *)CONCAT71(uStack_5f,local_60);
  puVar3 = &local_60;
  if (0xf < local_48) {
    puVar3 = puVar4;
  }
  sVar6 = 6;
  if (local_50 < 6) {
    sVar6 = local_50;
  }
  if (((sVar6 == 0) || (iVar2 = memcmp(puVar3,"/dance",sVar6), iVar2 == 0)) && (uVar1 == 6)) {
    FUN_1400b8174(param_1 + 0x3c8);
    DAT_14040b7ac = DAT_14040b7ac - ((int)DAT_14040b7a8 + (int)DAT_14040b7b0);
  }
  else {
    puVar3 = &local_60;
    if (0xf < uVar5) {
      puVar3 = puVar4;
    }
    sVar6 = 4;
    if (uVar1 < 4) {
      sVar6 = uVar1;
    }
    if (((sVar6 == 0) || (iVar2 = memcmp(puVar3,&DAT_140360e9c,sVar6), iVar2 == 0)) && (uVar1 == 4))
    {
      iVar2 = FUN_1402d3d58();
      if (iVar2 % 100 == 0x25) {
        DAT_14040b7b0 = DAT_14040b7b0 + (float)(int)DAT_14040b7a8;
      }
      FUN_1400b81dc(param_1 + 0x3c8);
LAB_14024ff43:
      DAT_14040b7ac = DAT_14040b7ac + 1;
    }
    else {
      puVar3 = &local_60;
      if (0xf < uVar5) {
        puVar3 = puVar4;
      }
      sVar6 = 7;
      if (uVar1 < 7) {
        sVar6 = uVar1;
      }
      if (((sVar6 == 0) || (iVar2 = memcmp(puVar3,"/shower",sVar6), iVar2 == 0)) && (uVar1 == 7)) {
        FUN_1400b8254(param_1 + 0x3c8);
      }
      else {
        puVar3 = &local_60;
        if (0xf < uVar5) {
          puVar3 = puVar4;
        }
        sVar6 = 9;
        if (uVar1 < 9) {
          sVar6 = uVar1;
        }
        if (((sVar6 == 0) || (iVar2 = memcmp(puVar3,"/rolleyes",sVar6), iVar2 == 0)) && (uVar1 == 9)
           ) {
          FUN_1400b8968(param_1 + 0x3c8);
        }
        else {
          puVar3 = &local_60;
          if (0xf < uVar5) {
            puVar3 = puVar4;
          }
          sVar6 = 8;
          if (uVar1 < 8) {
            sVar6 = uVar1;
          }
          if (((sVar6 == 0) || (iVar2 = memcmp(puVar3,"/furious",sVar6), iVar2 == 0)) &&
             (uVar1 == 8)) {
            FUN_1400b89b8(param_1 + 0x3c8);
          }
          else {
            puVar3 = &local_60;
            if (0xf < uVar5) {
              puVar3 = puVar4;
            }
            sVar6 = 6;
            if (uVar1 < 6) {
              sVar6 = uVar1;
            }
            if (((sVar6 == 0) || (iVar2 = memcmp(puVar3,"/sleep",sVar6), iVar2 == 0)) &&
               (uVar1 == 6)) {
              FUN_1400b82a4(param_1 + 0x3c8);
            }
            else {
              puVar3 = &local_60;
              if (0xf < uVar5) {
                puVar3 = puVar4;
              }
              sVar6 = 4;
              if (uVar1 < 4) {
                sVar6 = uVar1;
              }
              if (((sVar6 == 0) || (iVar2 = memcmp(puVar3,&DAT_140360ecc,sVar6), iVar2 == 0)) &&
                 (uVar1 == 4)) {
                DAT_14040b7b0 = DAT_14040b7b0 + 279963.0;
                FUN_1400b8778(param_1 + 0x3c8);
              }
              else {
                puVar3 = &local_60;
                if (0xf < uVar5) {
                  puVar3 = puVar4;
                }
                sVar6 = 4;
                if (uVar1 < 4) {
                  sVar6 = uVar1;
                }
                if (((sVar6 == 0) || (iVar2 = memcmp(puVar3,&DAT_140360ed4,sVar6), iVar2 == 0)) &&
                   (uVar1 == 4)) {
                  FUN_1400b835c(param_1 + 0x3c8);
                }
                else {
                  puVar3 = &local_60;
                  if (0xf < uVar5) {
                    puVar3 = puVar4;
                  }
                  sVar6 = 4;
                  if (uVar1 < 4) {
                    sVar6 = uVar1;
                  }
                  if (((sVar6 == 0) || (iVar2 = memcmp(puVar3,&DAT_140360edc,sVar6), iVar2 == 0)) &&
                     (uVar1 == 4)) {
                    FUN_1400b87b0(param_1 + 0x3c8);
                  }
                  else {
                    puVar3 = &local_60;
                    if (0xf < uVar5) {
                      puVar3 = puVar4;
                    }
                    sVar6 = 5;
                    if (uVar1 < 5) {
                      sVar6 = uVar1;
                    }
                    if (((sVar6 == 0) || (iVar2 = memcmp(puVar3,"/fold",sVar6), iVar2 == 0)) &&
                       (uVar1 == 5)) {
                      if (DAT_14040b7b0 < 24.57) {
                        DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
                      }
                      FUN_1400b8804(param_1 + 0x3c8);
                      goto LAB_14024ff43;
                    }
                    puVar3 = &local_60;
                    if (0xf < uVar5) {
                      puVar3 = puVar4;
                    }
                    sVar6 = 3;
                    if (uVar1 < 3) {
                      sVar6 = uVar1;
                    }
                    if (((sVar6 == 0) || (iVar2 = memcmp(puVar3,&DAT_1403609c4,sVar6), iVar2 == 0))
                       && (uVar1 == 3)) {
                      FUN_1400b83a4(param_1 + 0x3c8);
                      DAT_14040b7b0 = DAT_14040b7b0 + 5.0;
                    }
                    else {
                      puVar3 = &local_60;
                      if (0xf < uVar5) {
                        puVar3 = puVar4;
                      }
                      sVar6 = 2;
                      if (uVar1 < 2) {
                        sVar6 = uVar1;
                      }
                      if (((sVar6 == 0) || (iVar2 = memcmp(puVar3,&DAT_140360a14,sVar6), iVar2 == 0)
                          ) && (uVar1 == 2)) {
                        *(undefined4 *)(param_1 + 0x1b4) = 3;
                        *(undefined4 *)(param_1 + 0x1b8) = 0x40400000;
                        DAT_14040b7ac = DAT_14040b7ac + 0x31;
                        goto LAB_1402504ad;
                      }
                      puVar3 = &local_60;
                      if (0xf < uVar5) {
                        puVar3 = puVar4;
                      }
                      sVar6 = 3;
                      if (uVar1 < 3) {
                        sVar6 = uVar1;
                      }
                      if (((sVar6 == 0) || (iVar2 = memcmp(puVar3,&DAT_140360a5c,sVar6), iVar2 == 0)
                          ) && (uVar1 == 3)) {
                        if (DAT_14040b7b0 < 168.948) {
                          DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
                        }
                        FUN_1400b83d4(param_1 + 0x3c8);
                      }
                      else {
                        puVar3 = &local_60;
                        if (0xf < uVar5) {
                          puVar3 = puVar4;
                        }
                        sVar6 = 5;
                        if (uVar1 < 5) {
                          sVar6 = uVar1;
                        }
                        if (((sVar6 != 0) && (iVar2 = memcmp(puVar3,"/wave",sVar6), iVar2 != 0)) ||
                           (uVar1 != 5)) {
                          puVar3 = &local_60;
                          if (0xf < uVar5) {
                            puVar3 = puVar4;
                          }
                          sVar6 = 5;
                          if (uVar1 < 5) {
                            sVar6 = uVar1;
                          }
                          if (((sVar6 == 0) || (iVar2 = memcmp(puVar3,"/love",sVar6), iVar2 == 0))
                             && (uVar1 == 5)) {
                            DAT_14040b7b0 = DAT_14040b7b0 + 7.0;
                            *(undefined4 *)(param_1 + 0x1b4) = 0xe;
                            *(undefined4 *)(param_1 + 0x1b8) = 0x40400000;
                            DAT_14040b7ac = DAT_14040b7ac + 0xf;
                            goto LAB_1402504ad;
                          }
                          puVar3 = &local_60;
                          if (0xf < uVar5) {
                            puVar3 = puVar4;
                          }
                          sVar6 = 4;
                          if (uVar1 < 4) {
                            sVar6 = uVar1;
                          }
                          if (((sVar6 == 0) ||
                              (iVar2 = memcmp(puVar3,&DAT_140360ef4,sVar6), iVar2 == 0)) &&
                             (uVar1 == 4)) {
                            *(undefined4 *)(param_1 + 0x1b4) = 8;
                          }
                          else {
                            puVar3 = &local_60;
                            if (0xf < uVar5) {
                              puVar3 = puVar4;
                            }
                            sVar6 = 6;
                            if (uVar1 < 6) {
                              sVar6 = uVar1;
                            }
                            if (((sVar6 != 0) && (iVar2 = memcmp(puVar3,"/troll",sVar6), iVar2 != 0)
                                ) || (uVar1 != 6)) {
                              puVar3 = &local_60;
                              if (0xf < uVar5) {
                                puVar3 = puVar4;
                              }
                              sVar6 = 6;
                              if (uVar1 < 6) {
                                sVar6 = uVar1;
                              }
                              if (((sVar6 == 0) ||
                                  (iVar2 = memcmp(puVar3,"/cheer",sVar6), iVar2 == 0)) &&
                                 (uVar1 == 6)) {
                                FUN_1400b8224(param_1 + 0x3c8);
                              }
                              else {
                                puVar3 = &local_60;
                                if (0xf < uVar5) {
                                  puVar3 = puVar4;
                                }
                                FUN_1400999a8("Unknown action: %s",puVar3);
                              }
                              goto LAB_1402504a5;
                            }
                            DAT_14040b7b0 = DAT_14040b7b0 + 0.0;
                            *(undefined4 *)(param_1 + 0x1b4) = 0xf;
                          }
                          *(undefined4 *)(param_1 + 0x1b8) = 0x40400000;
                          goto LAB_1402504ad;
                        }
                        FUN_1400b8134(param_1 + 0x3c8);
                      }
                    }
                  }
                }
              }
            }
          }
        }
      }
    }
  }
LAB_1402504a5:
  puVar4 = (undefined1 *)CONCAT71(uStack_5f,local_60);
  uVar5 = local_48;
LAB_1402504ad:
  if (0xf < uVar5) {
    FUN_140004184(puVar4,uVar5 + 1,1);
  }
  return;
}


