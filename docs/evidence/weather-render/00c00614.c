/* WARNING: Removing unreachable block (ram,0x00c00af8) */
/* WARNING: Removing unreachable block (ram,0x00c00ab8) */
/* WARNING: Removing unreachable block (ram,0x00c00a78) */
/* WARNING: Removing unreachable block (ram,0x00c00a38) */
/* WARNING: Removing unreachable block (ram,0x00c00a18) */
/* WARNING: Removing unreachable block (ram,0x00c00a58) */
/* WARNING: Removing unreachable block (ram,0x00c00a98) */
/* WARNING: Removing unreachable block (ram,0x00c00ad8) */
/* WARNING: Removing unreachable block (ram,0x00c00b18) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Monochrome::Background_Monochrome() */

void __thiscall Background_Monochrome::Background_Monochrome(Background_Monochrome *this)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  undefined8 uVar5;
  undefined8 *puVar6;
  Background_Clouds *pBVar7;
  int *piVar8;
  SurfaceAnim *this_00;
  Surface *this_01;
  long lVar9;
  undefined1 auStack_d0 [8];
  long local_c8;
  undefined1 auStack_c0 [8];
  long local_b8;
  long local_b0;
  undefined1 auStack_a8 [8];
  long local_a0;
  long local_98;
  undefined1 auStack_90 [8];
  long local_88;
  long local_80;
  undefined1 auStack_78 [8];
  long local_70;
  long local_68 [2];
  long local_58;

  lVar4 = ___stack_chk_guard;
  local_58 = ___stack_chk_guard;
  Background::Background((Background *)this);
  this_00 = (SurfaceAnim *)(this + 0xa8);
  *(undefined ***)this = &PTR__Background_Monochrome_01488170;
  SurfaceAnim::SurfaceAnim(this_00);
  this[0x19] = (Background_Monochrome)0x0;
  *(undefined4 *)(this + 0xe0) = 2;
  uVar5 = GetApp();
  FUN_010edbf8(&local_70,"game/sun_monochrome.rttex",auStack_78);
  App::GetSmartFileName(local_68,uVar5,&local_70);
  Surface::LoadFile((Surface *)this_00,local_68,0);
  if ((undefined8 *)(local_68[0] + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_68[0] + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_68[0] + -0x18));
    }
  }
  if ((undefined8 *)(local_70 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_70 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_70 + -0x18));
    }
  }
  SurfaceAnim::SetupAnim(this_00,1,1);
  puVar6 = operator_new__(0x128);
  this_01 = (Surface *)(puVar6 + 1);
  *puVar6 = 3;
  Surface::Surface(this_01);
  Surface::Surface((Surface *)(puVar6 + 0xd));
  Surface::Surface((Surface *)(puVar6 + 0x19));
  *(Surface **)(this + 0x118) = this_01;
  *(undefined4 *)(puVar6 + 8) = 2;
  *(undefined4 *)(puVar6 + 0x14) = 2;
  *(undefined4 *)(puVar6 + 0x20) = 2;
  uVar5 = GetApp();
  FUN_010edbf8(&local_88,"game/hills3_monochrome.rttex",auStack_90);
  App::GetSmartFileName(&local_80,uVar5,&local_88);
  Surface::LoadFile(this_01,&local_80,0);
  if ((undefined8 *)(local_80 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_80 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_80 + -0x18));
    }
  }
  if ((undefined8 *)(local_88 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_88 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_88 + -0x18));
    }
  }
  lVar9 = *(long *)(this + 0x118);
  uVar5 = GetApp();
  FUN_010edbf8(&local_a0,"game/hills2_monochrome.rttex",auStack_a8);
  App::GetSmartFileName(&local_98,uVar5,&local_a0);
  Surface::LoadFile((Surface *)(lVar9 + 0x60),&local_98,0);
  if ((undefined8 *)(local_98 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_98 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_98 + -0x18));
    }
  }
  if ((undefined8 *)(local_a0 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_a0 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_a0 + -0x18));
    }
  }
  lVar9 = *(long *)(this + 0x118);
  uVar5 = GetApp();
  FUN_010edbf8(&local_b8,"game/hills1_monochrome.rttex",auStack_c0);
  App::GetSmartFileName(&local_b0,uVar5,&local_b8);
  Surface::LoadFile((Surface *)(lVar9 + 0xc0),&local_b0,0);
  if ((undefined8 *)(local_b0 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_b0 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_b0 + -0x18));
    }
  }
  if ((undefined8 *)(local_b8 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_b8 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_b8 + -0x18));
    }
  }
  *(undefined8 *)(this + 0x28) = 0x3f8000003f800000;
  pBVar7 = operator_new(0x98);
  FUN_010edbf8(&local_c8,"game/cloud_monochrome.rttex",auStack_d0);
  Background_Clouds::Background_Clouds(pBVar7,this,&local_c8,0,0);
  *(Background_Clouds **)(this + 0xa0) = pBVar7;
  if ((undefined8 *)(local_c8 + -0x18) != &DAT_016128d0) {
    piVar8 = (int *)(local_c8 + -8);
    do {
      iVar1 = *piVar8;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar8,0x10);
      if (bVar3) {
        *piVar8 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_c8 + -0x18));
    }
  }
  *(undefined4 *)(this + 0x1c) = 0x3f800000;
  if (lVar4 != local_58) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
