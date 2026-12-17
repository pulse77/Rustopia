/* WARNING: Removing unreachable block (ram,0x00a8959c) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* NetAvatar::OnAction(VariantList*) */
void __thiscall NetAvatar::OnAction(NetAvatar *this,VariantList *param_1)
{
  char cVar1;
  bool bVar2;
  long lVar3;
  int iVar4;
  int *piVar5;
  long local_38 [2];
  long local_28;
  lVar3 = ___stack_chk_guard;
  local_28 = ___stack_chk_guard;
  FUN_010f1568(local_38,param_1 + 0x20);
  iVar4 = FUN_010efa20(local_38,"/dance");
  if (iVar4 == 0) {
    AvatarRenderData::OnDance((AvatarRenderData *)(this + 0x308));
  }
  else {
    iVar4 = FUN_010efa20(local_38,&DAT_01125d12);
    if (iVar4 == 0) {
      AvatarRenderData::OnDanceDab((AvatarRenderData *)(this + 0x308));
    }
    else {
      iVar4 = FUN_010efa20(local_38,"/shower");
      if (iVar4 == 0) {
        AvatarRenderData::OnShower((AvatarRenderData *)(this + 0x308));
      }
      else {
        iVar4 = FUN_010efa20(local_38,"/rolleyes");
        if (iVar4 == 0) {
          AvatarRenderData::OnRollEyes((AvatarRenderData *)(this + 0x308));
        }
        else {
          iVar4 = FUN_010efa20(local_38,"/furious");
          if (iVar4 == 0) {
            AvatarRenderData::OnFurious((AvatarRenderData *)(this + 0x308));
          }
          else {
            iVar4 = FUN_010efa20(local_38,"/sleep");
            if (iVar4 == 0) {
              AvatarRenderData::OnSleep((AvatarRenderData *)(this + 0x308));
            }
            else {
              iVar4 = FUN_010efa20(local_38,&DAT_01125d39);
              if (iVar4 == 0) {
                AvatarRenderData::OnOMG((AvatarRenderData *)(this + 0x308));
              }
              else {
                iVar4 = FUN_010efa20(local_38,&DAT_01125d3e);
                if (iVar4 == 0) {
                  AvatarRenderData::OnNod((AvatarRenderData *)(this + 0x308));
                }
                else {
                  iVar4 = FUN_010efa20(local_38,&DAT_01125d43);
                  if (iVar4 == 0) {
                    AvatarRenderData::OnShrug((AvatarRenderData *)(this + 0x308));
                  }
                  else {
                    iVar4 = FUN_010efa20(local_38,"/fold");
                    if (iVar4 == 0) {
                      AvatarRenderData::OnFoldArms((AvatarRenderData *)(this + 0x308));
                    }
                    else {
                      iVar4 = FUN_010efa20(local_38,&DAT_01125d4e);
                      if (iVar4 == 0) {
                        AvatarRenderData::OnShakeHead((AvatarRenderData *)(this + 0x308));
                      }
                      else {
                        iVar4 = FUN_010efa20(local_38,&DAT_0111d3bd);
                        if (iVar4 == 0) {
                          *(undefined8 *)(this + 0x158) = 0x4040000000000003;
                        }
                        else {
                          iVar4 = FUN_010efa20(local_38,&DAT_01125d52);
                          if (iVar4 == 0) {
                            AvatarRenderData::OnFacePalm((AvatarRenderData *)(this + 0x308));
                          }
                          else {
                            iVar4 = FUN_010efa20(local_38,"/wave");
                            if (iVar4 == 0) {
                              AvatarRenderData::OnWave((AvatarRenderData *)(this + 0x308));
                            }
                            else {
                              iVar4 = FUN_010efa20(local_38,&DAT_01125d5c);
                              if (iVar4 == 0) {
                                *(undefined8 *)(this + 0x158) = 0x404000000000000e;
                              }
                              else {
                                iVar4 = FUN_010efa20(local_38,&DAT_01125d62);
                                if (iVar4 == 0) {
                                  *(undefined8 *)(this + 0x158) = 0x4040000000000008;
                                }
                                else {
                                  iVar4 = FUN_010efa20(local_38,"/troll");
                                  if (iVar4 == 0) {
                                    *(undefined8 *)(this + 0x158) = 0x404000000000000f;
                                  }
                                  else {
                                    iVar4 = FUN_010efa20(local_38,"/cheer");
                                    if (iVar4 == 0) {
                                      AvatarRenderData::OnCheer((AvatarRenderData *)(this + 0x308));
                                    }
                                    else {
                                      LogMsg("Unknown action: %s",local_38[0]);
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
              }
            }
          }
        }
      }
    }
  }
  if ((undefined8 *)(local_38[0] + -0x18) != &DAT_016128d0) {
    piVar5 = (int *)(local_38[0] + -8);
    do {
      iVar4 = *piVar5;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar5,0x10);
      if (bVar2) {
        *piVar5 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar4 < 1) {
      operator_delete((undefined8 *)(local_38[0] + -0x18));
    }
  }
  if (lVar3 != local_28) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
