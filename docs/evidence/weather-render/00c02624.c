
/* WARNING: Removing unreachable block (ram,0x00c028b0) */
/* WARNING: Removing unreachable block (ram,0x00c02870) */
/* WARNING: Removing unreachable block (ram,0x00c02850) */
/* WARNING: Removing unreachable block (ram,0x00c02890) */
/* WARNING: Removing unreachable block (ram,0x00c028d0) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_DigitalRain::ActiveBGM(bool) */

void __thiscall Background_DigitalRain::ActiveBGM(Background_DigitalRain *this,bool param_1)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  long *plVar5;
  LoopingSound *this_00;
  undefined8 uVar6;
  int *piVar7;
  undefined1 auStack_88 [8];
  long local_80;
  long local_78;
  undefined1 auStack_70 [8];
  long local_68;
  undefined1 auStack_60 [8];
  long local_58;
  undefined1 auStack_50 [8];
  long local_48 [2];
  long local_38;
  
  lVar4 = ___stack_chk_guard;
  local_38 = ___stack_chk_guard;
  plVar5 = *(long **)(this + 0x138);
  if ((plVar5 == (long *)0x0) && (param_1)) {
    this_00 = operator_new(0x58);
    LoopingSound::LoopingSound(this_00);
    *(LoopingSound **)(this + 0x138) = this_00;
    FUN_010edbf8(local_48,"",auStack_50);
    FUN_010edbf8(&local_58,"",auStack_60);
    FUN_010edbf8(&local_68,"",auStack_70);
    uVar6 = GetApp();
    FUN_010edbf8(&local_80,"audio/mp3/digital_rain.mp3",auStack_88);
    App::GetSmartFileName(&local_78,uVar6,&local_80);
    LoopingSound::Init(this_00,local_48,&local_58,&local_68,&local_78,0);
    if ((undefined8 *)(local_78 + -0x18) != &DAT_016128d0) {
      piVar7 = (int *)(local_78 + -8);
      do {
        iVar1 = *piVar7;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
        if (bVar3) {
          *piVar7 = iVar1 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_78 + -0x18));
      }
    }
    if ((undefined8 *)(local_80 + -0x18) != &DAT_016128d0) {
      piVar7 = (int *)(local_80 + -8);
      do {
        iVar1 = *piVar7;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
        if (bVar3) {
          *piVar7 = iVar1 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_80 + -0x18));
      }
    }
    if ((undefined8 *)(local_68 + -0x18) != &DAT_016128d0) {
      piVar7 = (int *)(local_68 + -8);
      do {
        iVar1 = *piVar7;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
        if (bVar3) {
          *piVar7 = iVar1 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_68 + -0x18));
      }
    }
    if ((undefined8 *)(local_58 + -0x18) != &DAT_016128d0) {
      piVar7 = (int *)(local_58 + -8);
      do {
        iVar1 = *piVar7;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
        if (bVar3) {
          *piVar7 = iVar1 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_58 + -0x18));
      }
    }
    if ((undefined8 *)(local_48[0] + -0x18) != &DAT_016128d0) {
      piVar7 = (int *)(local_48[0] + -8);
      do {
        iVar1 = *piVar7;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
        if (bVar3) {
          *piVar7 = iVar1 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_48[0] + -0x18));
      }
    }
    (**(code **)(*(long *)this + 0x38))(0x3f800000,this);
  }
  else if ((plVar5 != (long *)0x0) && (!param_1)) {
    (**(code **)(*plVar5 + 8))();
    *(undefined8 *)(this + 0x138) = 0;
  }
  if (lVar4 != local_38) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}

