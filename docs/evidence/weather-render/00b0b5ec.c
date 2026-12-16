/* WARNING: Removing unreachable block (ram,0x00b0ba48) */
/* WARNING: Removing unreachable block (ram,0x00b0ba08) */
/* WARNING: Removing unreachable block (ram,0x00b0b9c8) */
/* WARNING: Removing unreachable block (ram,0x00b0b988) */
/* WARNING: Removing unreachable block (ram,0x00b0b9a8) */
/* WARNING: Removing unreachable block (ram,0x00b0b9e8) */
/* WARNING: Removing unreachable block (ram,0x00b0ba28) */
/* WARNING: Removing unreachable block (ram,0x00b0ba68) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_NightSnow::Background_NightSnow() */

void __thiscall Background_NightSnow::Background_NightSnow(Background_NightSnow *this)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  undefined8 *puVar5;
  undefined8 uVar6;
  int *piVar7;
  Surface *this_00;
  long lVar8;
  undefined4 uVar9;
  undefined1 auStack_b0 [8];
  long local_a8;
  long local_a0;
  undefined1 auStack_98 [8];
  long local_90;
  long local_88;
  undefined1 auStack_80 [8];
  long local_78;
  long local_70;
  undefined1 auStack_68 [8];
  long local_60;
  long local_58 [2];
  long local_48;

  lVar4 = ___stack_chk_guard;
  local_48 = ___stack_chk_guard;
  Background::Background((Background *)this);
  *(undefined8 *)(this + 0xa4) = 0;
  *(undefined ***)this = &PTR__Background_NightSnow_0147ee80;
  Surface::Surface((Surface *)(this + 0xb0));
  *(undefined8 *)(this + 0x128) = 0;
  *(undefined8 *)(this + 0x130) = 0;
  *(undefined8 *)(this + 0x120) = 0;
  this[0x19] = (Background_NightSnow)0x1;
  puVar5 = operator_new__(0x128);
  this_00 = (Surface *)(puVar5 + 1);
  *puVar5 = 3;
  Surface::Surface(this_00);
  Surface::Surface((Surface *)(puVar5 + 0xd));
  Surface::Surface((Surface *)(puVar5 + 0x19));
  *(Surface **)(this + 0x110) = this_00;
  *(undefined4 *)(puVar5 + 8) = 2;
  *(undefined4 *)(puVar5 + 0x14) = 2;
  *(undefined4 *)(puVar5 + 0x20) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_60,"game/snowy_hill.rttex",auStack_68);
  App::GetSmartFileName(local_58,uVar6,&local_60);
  Surface::LoadFile(this_00,local_58,0);
  if ((undefined8 *)(local_58[0] + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_58[0] + -8);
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
      operator_delete((undefined8 *)(local_58[0] + -0x18));
                    /* catch() { ... } // from try @ 00b0b09c with catch @ 00b0b9a4 */
    }
  }
  if ((undefined8 *)(local_60 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_60 + -8);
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
      operator_delete((undefined8 *)(local_60 + -0x18));
    }
  }
  lVar8 = *(long *)(this + 0x110);
  uVar6 = GetApp();
  FUN_010edbf8(&local_78,"game/hills2.rttex",auStack_80);
  App::GetSmartFileName(&local_70,uVar6,&local_78);
  Surface::LoadFile((Surface *)(lVar8 + 0x60),&local_70,0);
  if ((undefined8 *)(local_70 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_70 + -8);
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
      operator_delete((undefined8 *)(local_70 + -0x18));
    }
  }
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
                    /* catch() { ... } // from try @ 00b0b020 with catch @ 00b0b9f4 */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_78 + -0x18));
    }
  }
  lVar8 = *(long *)(this + 0x110);
  uVar6 = GetApp();
  FUN_010edbf8(&local_90,"game/hills1.rttex",auStack_98);
  App::GetSmartFileName(&local_88,uVar6,&local_90);
  Surface::LoadFile((Surface *)(lVar8 + 0xc0),&local_88,0);
  if ((undefined8 *)(local_88 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_88 + -8);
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
      operator_delete((undefined8 *)(local_88 + -0x18));
    }
  }
  if ((undefined8 *)(local_90 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_90 + -8);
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
      operator_delete((undefined8 *)(local_90 + -0x18));
    }
  }
  *(undefined4 *)(this + 0xe8) = 2;
  uVar6 = GetApp();
  FUN_010edbf8(&local_a8,"game/city_clouds2.rttex",auStack_b0);
  App::GetSmartFileName(&local_a0,uVar6,&local_a8);
  Surface::LoadFile((Surface *)(this + 0xb0),&local_a0,0);
  if ((undefined8 *)(local_a0 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_a0 + -8);
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
                    /* catch() { ... } // from try @ 00b0afc0 with catch @ 00b0b95c */
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_a0 + -0x18));
                    /* catch() { ... } // from try @ 00b0b084 with catch @ 00b0ba64 */
    }
  }
  if ((undefined8 *)(local_a8 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_a8 + -8);
    do {
      iVar1 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* catch() { ... } // from try @ 00b0b0f4 with catch @ 00b0ba78 */
    if (iVar1 < 1) {
                    /* catch() { ... } // from try @ 00b0b108 with catch @ 00b0ba7c */
      operator_delete((undefined8 *)(local_a8 + -0x18));
    }
  }
  *(undefined4 *)(this + 0x28) = 0x3f800000;
  *(undefined4 *)(this + 0x2c) = 0x3f800000;
  *(undefined4 *)(this + 0x1c) = 0x3f800000;
  uVar9 = RandomRangeFloat(0.0,1024.0);
  *(undefined4 *)(this + 0x118) = uVar9;
  if (lVar4 != local_48) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
