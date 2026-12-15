
/* WARNING: Removing unreachable block (ram,0x00b98cc8) */
/* WARNING: Removing unreachable block (ram,0x00b98f50) */
/* WARNING: Removing unreachable block (ram,0x00b98f10) */
/* WARNING: Removing unreachable block (ram,0x00b98ed0) */
/* WARNING: Removing unreachable block (ram,0x00b98e70) */
/* WARNING: Removing unreachable block (ram,0x00b99030) */
/* WARNING: Removing unreachable block (ram,0x00b98ff0) */
/* WARNING: Removing unreachable block (ram,0x00b98fb0) */
/* WARNING: Removing unreachable block (ram,0x00b98f70) */
/* WARNING: Removing unreachable block (ram,0x00b98b00) */
/* WARNING: Removing unreachable block (ram,0x00b98ae0) */
/* WARNING: Removing unreachable block (ram,0x00b98b68) */
/* WARNING: Removing unreachable block (ram,0x00b98f90) */
/* WARNING: Removing unreachable block (ram,0x00b98fd0) */
/* WARNING: Removing unreachable block (ram,0x00b99010) */
/* WARNING: Removing unreachable block (ram,0x00b99050) */
/* WARNING: Removing unreachable block (ram,0x00b98e90) */
/* WARNING: Removing unreachable block (ram,0x00b98eb0) */
/* WARNING: Removing unreachable block (ram,0x00b98ef0) */
/* WARNING: Removing unreachable block (ram,0x00b98f30) */
/* WARNING: Removing unreachable block (ram,0x00b98e2c) */
/* WARNING: Removing unreachable block (ram,0x00b99070) */
/* WARNING: Removing unreachable block (ram,0x00b98ca8) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* PrivacyMenuOnSelect(VariantList*) */

void PrivacyMenuOnSelect(VariantList *param_1)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  int iVar5;
  undefined4 uVar6;
  Entity *pEVar7;
  long lVar8;
  MessageManager *pMVar9;
  undefined8 *puVar10;
  int *piVar11;
  undefined8 uVar12;
  long lVar13;
  undefined1 auStack_1a8 [8];
  long local_1a0;
  undefined1 auStack_198 [8];
  long local_190;
  undefined1 auStack_188 [8];
  long local_180;
  undefined1 auStack_178 [8];
  long local_170;
  undefined1 auStack_168 [8];
  long local_160;
  undefined1 auStack_158 [8];
  long local_150;
  long local_148;
  undefined1 auStack_140 [8];
  long local_138;
  undefined1 auStack_130 [8];
  long local_128;
  long local_120;
  undefined1 auStack_118 [8];
  long local_110;
  undefined1 auStack_108 [8];
  long local_100;
  undefined1 auStack_f8 [8];
  long local_f0;
  undefined1 auStack_e8 [8];
  long local_e0;
  undefined1 auStack_d8 [8];
  long local_d0;
  undefined1 auStack_c8 [8];
  long local_c0;
  long local_b8;
  undefined1 auStack_b0 [8];
  long local_a8;
  undefined1 auStack_a0 [8];
  long local_98;
  long local_90;
  undefined1 auStack_88 [8];
  long local_80;
  undefined1 auStack_78 [8];
  long local_70;
  long local_68;
  undefined1 auStack_60 [8];
  long local_58 [2];
  long local_48;
  
  lVar4 = ___stack_chk_guard;
  local_48 = ___stack_chk_guard;
  if (*(int *)(param_1 + 0x30) == 0) {
    *(undefined4 *)(param_1 + 0x30) = 6;
    *(undefined8 *)(param_1 + 0x38) = 0;
    if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
          **)(param_1 + 0x58) !=
        (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
         *)0x0) {
      boost::
      signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
      ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                     **)(param_1 + 0x58),param_1 + 0x30);
    }
  }
  lVar13 = *(long *)(param_1 + 0x38);
  pEVar7 = (Entity *)GetEntityRoot();
  FUN_010edbf8(local_58,"PrivacyMenu",auStack_60);
  Entity::GetEntityByName(pEVar7,(string *)local_58);
  if ((undefined8 *)(local_58[0] + -0x18) != &DAT_016128d0) {
    piVar11 = (int *)(local_58[0] + -8);
    do {
      iVar5 = *piVar11;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar11,0x10);
      if (bVar3) {
        *piVar11 = iVar5 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar5 < 1) {
      operator_delete((undefined8 *)(local_58[0] + -0x18));
    }
  }
  lVar8 = lVar13 + 0x48;
  FUN_010f1568(&local_68,lVar8);
  iVar5 = FUN_010efa20(&local_68,"Back");
                    /* try { // try from 00b985f0 to 00c986ab has its CatchHandler @ 00b97770 */
  if ((undefined8 *)(local_68 + -0x18) != &DAT_016128d0) {
    piVar11 = (int *)(local_68 + -8);
    do {
      iVar1 = *piVar11;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar11,0x10);
      if (bVar3) {
        *piVar11 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_68 + -0x18));
    }
  }
  if (iVar5 == 0) {
    pEVar7 = (Entity *)GetEntityRoot();
    FUN_010edbf8(&local_70,"pop_up_darken",auStack_78);
    lVar8 = Entity::GetEntityByName(pEVar7,(string *)&local_70);
                    /* try { // try from 00b986ac to 00c986b7 has its CatchHandler @ 00b986bc */
    if ((undefined8 *)(local_70 + -0x18) != &DAT_016128d0) {
      piVar11 = (int *)(local_70 + -8);
      do {
        iVar5 = *piVar11;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar11,0x10);
        if (bVar3) {
          *piVar11 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_70 + -0x18));
      }
    }
                    /* try { // try from 00b986b8 to 00c986f3 has its CatchHandler @ 00b97770 */
    if (lVar8 == 0) {
                    /* catch() { ... } // from try @ 00b97f6c with catch @ 00b986bc
                       catch() { ... } // from try @ 00b986ac with catch @ 00b986bc */
      DisableAllButtonsEntity(*(Entity **)(lVar13 + 0xd8),true);
      SlideScreen(*(Entity **)(lVar13 + 0xd8),false,500,0);
      pMVar9 = (MessageManager *)GetMessageManager();
      uVar12 = *(undefined8 *)(lVar13 + 0xd8);
      FUN_010edbf8(&local_80,&LAB_01114be8,auStack_88);
      uVar6 = GetTiming();
      MessageManager::CallEntityFunction(pMVar9,uVar12,500,&local_80,0,uVar6);
      if ((undefined8 *)(local_80 + -0x18) != &DAT_016128d0) {
        piVar11 = (int *)(local_80 + -8);
        do {
          iVar5 = *piVar11;
          cVar2 = '\x01';
          bVar3 = (bool)ExclusiveMonitorPass(piVar11,0x10);
          if (bVar3) {
            *piVar11 = iVar5 + -1;
            cVar2 = ExclusiveMonitorsStatus();
          }
        } while (cVar2 != '\0');
        if (iVar5 < 1) {
          operator_delete((undefined8 *)(local_80 + -0x18));
        }
      }
      AboutMenuCreate(*(Entity **)(*(long *)(lVar13 + 0xd8) + 0xd8));
    }
    goto LAB_00b98a50;
  }
  FUN_010f1568(&local_90,lVar8);
  iVar5 = FUN_010efa20(&local_90,"privacy");
  if ((undefined8 *)(local_90 + -0x18) != &DAT_016128d0) {
    piVar11 = (int *)(local_90 + -8);
    do {
      iVar1 = *piVar11;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar11,0x10);
      if (bVar3) {
        *piVar11 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_90 + -0x18));
    }
  }
  if (iVar5 == 0) {
    FUN_010edbf8(&local_98,"https://legal.ubi.com/privacypolicy",auStack_a0);
    uVar12 = *(undefined8 *)(*(long *)(*(long *)(lVar13 + 0xd8) + 0xd8) + 0xd8);
    FUN_010edbf8(&local_a8,"Would you like to visit our Privacy Policy page?",auStack_b0);
    FUN_010f1568(&local_b8,&local_98);
    FUN_010edbf8(&local_c0,"cancel",auStack_c8);
    FUN_010edbf8(&local_d0,"`wCancel",auStack_d8);
    FUN_010edbf8(&local_e0,"url",auStack_e8);
    FUN_010edbf8(&local_f0,"`wLaunch",auStack_f8);
    FUN_010edbf8(&local_100,"",auStack_108);
    FUN_010edbf8(&local_110,"",auStack_118);
    PopUpCreate(uVar12,&local_a8,&local_b8,&local_c0,&local_d0,&local_e0,&local_f0,1,&local_100,
                &local_110);
    if ((undefined8 *)(local_110 + -0x18) != &DAT_016128d0) {
      piVar11 = (int *)(local_110 + -8);
      do {
        iVar5 = *piVar11;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar11,0x10);
        if (bVar3) {
          *piVar11 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_110 + -0x18));
      }
    }
    if ((undefined8 *)(local_100 + -0x18) != &DAT_016128d0) {
      piVar11 = (int *)(local_100 + -8);
      do {
        iVar5 = *piVar11;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar11,0x10);
        if (bVar3) {
          *piVar11 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_100 + -0x18));
      }
    }
    if ((undefined8 *)(local_f0 + -0x18) != &DAT_016128d0) {
      piVar11 = (int *)(local_f0 + -8);
      do {
        iVar5 = *piVar11;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar11,0x10);
        if (bVar3) {
          *piVar11 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_f0 + -0x18));
      }
    }
    if ((undefined8 *)(local_e0 + -0x18) != &DAT_016128d0) {
      piVar11 = (int *)(local_e0 + -8);
      do {
        iVar5 = *piVar11;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar11,0x10);
        if (bVar3) {
          *piVar11 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_e0 + -0x18));
      }
    }
    if ((undefined8 *)(local_d0 + -0x18) != &DAT_016128d0) {
      piVar11 = (int *)(local_d0 + -8);
      do {
        iVar5 = *piVar11;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar11,0x10);
        if (bVar3) {
          *piVar11 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_d0 + -0x18));
      }
    }
    if ((undefined8 *)(local_c0 + -0x18) != &DAT_016128d0) {
      piVar11 = (int *)(local_c0 + -8);
      do {
        iVar5 = *piVar11;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar11,0x10);
        if (bVar3) {
          *piVar11 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_c0 + -0x18));
      }
    }
    if ((undefined8 *)(local_b8 + -0x18) != &DAT_016128d0) {
      piVar11 = (int *)(local_b8 + -8);
      do {
        iVar5 = *piVar11;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar11,0x10);
        if (bVar3) {
          *piVar11 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_b8 + -0x18));
      }
    }
    if ((undefined8 *)(local_a8 + -0x18) != &DAT_016128d0) {
      piVar11 = (int *)(local_a8 + -8);
      do {
        iVar5 = *piVar11;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar11,0x10);
        if (bVar3) {
          *piVar11 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_a8 + -0x18));
      }
    }
    puVar10 = (undefined8 *)(local_98 + -0x18);
    if (puVar10 == &DAT_016128d0) goto LAB_00b98a50;
    piVar11 = (int *)(local_98 + -8);
    do {
      iVar5 = *piVar11;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar11,0x10);
      if (bVar3) {
        *piVar11 = iVar5 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
  }
  else {
    FUN_010f1568(&local_120,lVar8);
    iVar5 = FUN_010efa20(&local_120,"terms");
    if ((undefined8 *)(local_120 + -0x18) != &DAT_016128d0) {
      piVar11 = (int *)(local_120 + -8);
      do {
        iVar1 = *piVar11;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar11,0x10);
        if (bVar3) {
          *piVar11 = iVar1 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_120 + -0x18));
      }
    }
    if (iVar5 != 0) {
      iVar5 = GetEntityRoot();
      Entity::PrintTreeAsText(iVar5);
      goto LAB_00b98a50;
    }
    FUN_010edbf8(&local_128,"https://legal.ubi.com/termsofuse",auStack_130);
    uVar12 = *(undefined8 *)(*(long *)(*(long *)(lVar13 + 0xd8) + 0xd8) + 0xd8);
    FUN_010edbf8(&local_138,"Would you like to visit our Terms Of Service page?",auStack_140);
    FUN_010f1568(&local_148,&local_128);
    FUN_010edbf8(&local_150,"cancel",auStack_158);
    FUN_010edbf8(&local_160,"`wCancel",auStack_168);
    FUN_010edbf8(&local_170,"url",auStack_178);
    FUN_010edbf8(&local_180,"`wLaunch",auStack_188);
    FUN_010edbf8(&local_190,"",auStack_198);
    FUN_010edbf8(&local_1a0,"",auStack_1a8);
    PopUpCreate(uVar12,&local_138,&local_148,&local_150,&local_160,&local_170,&local_180,1,
                &local_190,&local_1a0);
    if ((undefined8 *)(local_1a0 + -0x18) != &DAT_016128d0) {
      piVar11 = (int *)(local_1a0 + -8);
      do {
        iVar5 = *piVar11;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar11,0x10);
        if (bVar3) {
          *piVar11 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_1a0 + -0x18));
      }
    }
    if ((undefined8 *)(local_190 + -0x18) != &DAT_016128d0) {
      piVar11 = (int *)(local_190 + -8);
      do {
        iVar5 = *piVar11;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar11,0x10);
        if (bVar3) {
          *piVar11 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_190 + -0x18));
      }
    }
    if ((undefined8 *)(local_180 + -0x18) != &DAT_016128d0) {
      piVar11 = (int *)(local_180 + -8);
      do {
        iVar5 = *piVar11;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar11,0x10);
        if (bVar3) {
          *piVar11 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_180 + -0x18));
      }
    }
    if ((undefined8 *)(local_170 + -0x18) != &DAT_016128d0) {
      piVar11 = (int *)(local_170 + -8);
      do {
        iVar5 = *piVar11;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar11,0x10);
        if (bVar3) {
          *piVar11 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_170 + -0x18));
      }
    }
    if ((undefined8 *)(local_160 + -0x18) != &DAT_016128d0) {
      piVar11 = (int *)(local_160 + -8);
      do {
        iVar5 = *piVar11;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar11,0x10);
        if (bVar3) {
          *piVar11 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_160 + -0x18));
      }
    }
    if ((undefined8 *)(local_150 + -0x18) != &DAT_016128d0) {
      piVar11 = (int *)(local_150 + -8);
      do {
        iVar5 = *piVar11;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar11,0x10);
        if (bVar3) {
          *piVar11 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_150 + -0x18));
      }
    }
    if ((undefined8 *)(local_148 + -0x18) != &DAT_016128d0) {
      piVar11 = (int *)(local_148 + -8);
      do {
        iVar5 = *piVar11;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar11,0x10);
        if (bVar3) {
          *piVar11 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_148 + -0x18));
      }
    }
    if ((undefined8 *)(local_138 + -0x18) != &DAT_016128d0) {
      piVar11 = (int *)(local_138 + -8);
      do {
        iVar5 = *piVar11;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar11,0x10);
        if (bVar3) {
          *piVar11 = iVar5 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar5 < 1) {
        operator_delete((undefined8 *)(local_138 + -0x18));
      }
    }
    puVar10 = (undefined8 *)(local_128 + -0x18);
    if (puVar10 == &DAT_016128d0) goto LAB_00b98a50;
    piVar11 = (int *)(local_128 + -8);
    do {
      iVar5 = *piVar11;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar11,0x10);
      if (bVar3) {
        *piVar11 = iVar5 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
  }
  if (iVar5 < 1) {
    operator_delete(puVar10);
  }
LAB_00b98a50:
  if (lVar4 != local_48) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}

