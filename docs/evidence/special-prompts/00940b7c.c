/* WARNING: Removing unreachable block (ram,0x00940f98) */
/* WARNING: Removing unreachable block (ram,0x00941038) */
/* WARNING: Removing unreachable block (ram,0x00941018) */
/* WARNING: Removing unreachable block (ram,0x00940f30) */
/* WARNING: Removing unreachable block (ram,0x00940ff8) */
/* WARNING: Removing unreachable block (ram,0x00940fd8) */
/* WARNING: Removing unreachable block (ram,0x00941058) */
/* WARNING: Removing unreachable block (ram,0x00940fb8) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Tile::GetFishMountString() */

void Tile::GetFishMountString(void)

{
  int iVar1;
  byte bVar2;
  char cVar3;
  bool bVar4;
  long lVar5;
  uint uVar6;
  long in_x0;
  ItemInfoManager *this;
  int *piVar7;
  long *plVar8;
  undefined8 *puVar9;
  undefined8 *in_x8;
  int *piVar10;
  long lVar11;
  long local_b0;
  long local_a8;
  long local_a0;
  long local_98;
  long local_90;
  long local_88;
  long local_80;
  undefined1 *local_78 [4];
  long local_58;

  lVar5 = ___stack_chk_guard;
                    /* try { // try from 00940b8c to 00a40b93 has its CatchHandler @ 00940bb8 */
                    /* try { // try from 00940b94 to 00a40bcf has its CatchHandler @ 00940b44 */
  local_58 = ___stack_chk_guard;
  if (*(short *)(in_x0 + 4) == 0) {
    FUN_010edbf8();
  }
  else {
                    /* catch() { ... } // from try @ 00940b8c with catch @ 00940bb8 */
    if ((*(long *)(in_x0 + 0x28) == 0) || (*(int *)(*(long *)(in_x0 + 0x28) + 0x34) == 0)) {
      FUN_010edbf8();
    }
    else {
      this = (ItemInfoManager *)GetItemInfoManager();
      piVar7 = (int *)ItemInfoManager::GetItemByIDSafe
                                (this,*(int *)(*(long *)(in_x0 + 0x28) + 0x34));
                    /* try { // try from 00940bd8 to 00a40c0b has its CatchHandler @ 00940bd8
                       catch() { ... } // from try @ 00940bd8 with catch @ 00940bd8
                       catch() { ... } // from try @ 00940c10 with catch @ 00940bd8 */
      if (piVar7 == (int *)0x0) {
        FUN_010edbf8();
      }
      else {
        bVar2 = *(byte *)(*(long *)(in_x0 + 0x28) + 0x30);
        local_78[0] = &DAT_016128e8;
        FUN_010f1568(&local_80,*(long *)(in_x0 + 0x28) + 0x10);
                    /* try { // try from 00940c0c to 00a40c0f has its CatchHandler @ 00940c48 */
        plVar8 = (long *)(local_80 + -0x18);
        lVar11 = *plVar8;
                    /* try { // try from 00940c10 to 00a40c5f has its CatchHandler @ 00940bd8 */
        if (plVar8 != &DAT_016128d0) {
                    /* try { // try from 00940e7c to 00a40e9f has its CatchHandler @ 00940e5c */
          piVar10 = (int *)(local_80 + -8);
          do {
                    /* catch() { ... } // from try @ 00940e74 with catch @ 00940e8c */
            iVar1 = *piVar10;
            cVar3 = '\x01';
            bVar4 = (bool)ExclusiveMonitorPass(piVar10,0x10);
            if (bVar4) {
              *piVar10 = iVar1 + -1;
              cVar3 = ExclusiveMonitorsStatus();
            }
          } while (cVar3 != '\0');
          if (iVar1 < 1) {
            operator_delete(plVar8);
          }
        }
        if (lVar11 == 0) {
                    /* catch() { ... } // from try @ 00940c84 with catch @ 00940d2c */
                    /* catch() { ... } // from try @ 00940c98 with catch @ 00940d34 */
          FUN_010f01cc(local_78,&DAT_0111e556,2);
        }
        else {
          FUN_010f1568(&local_98,*(long *)(in_x0 + 0x28) + 0x10);
          plVar8 = (long *)FUN_010f03d0(&local_98,0,"\"",1);
          local_90 = *plVar8;
                    /* catch() { ... } // from try @ 00940c0c with catch @ 00940c48 */
          *plVar8 = (long)&DAT_016128e8;
                    /* catch() { ... } // from try @ 00940ca4 with catch @ 00940c60 */
          plVar8 = (long *)FUN_010ee814(&local_90,&DAT_0111e559,6);
          local_88 = *plVar8;
          *plVar8 = (long)&DAT_016128e8;
          FUN_010eec14(local_78,&local_88);
                    /* try { // try from 00940c84 to 00a40c97 has its CatchHandler @ 00940d2c */
          if ((undefined8 *)(local_88 + -0x18) != &DAT_016128d0) {
            piVar10 = (int *)(local_88 + -8);
            do {
              iVar1 = *piVar10;
              cVar3 = '\x01';
              bVar4 = (bool)ExclusiveMonitorPass(piVar10,0x10);
              if (bVar4) {
                *piVar10 = iVar1 + -1;
                cVar3 = ExclusiveMonitorsStatus();
              }
            } while (cVar3 != '\0');
            if (iVar1 < 1) {
              operator_delete((undefined8 *)(local_88 + -0x18));
            }
          }
                    /* try { // try from 00940c98 to 00a40ca3 has its CatchHandler @ 00940d34 */
          if ((undefined8 *)(local_90 + -0x18) != &DAT_016128d0) {
            piVar10 = (int *)(local_90 + -8);
            do {
              iVar1 = *piVar10;
              cVar3 = '\x01';
              bVar4 = (bool)ExclusiveMonitorPass(piVar10,0x10);
              if (bVar4) {
                *piVar10 = iVar1 + -1;
                cVar3 = ExclusiveMonitorsStatus();
              }
            } while (cVar3 != '\0');
            if (iVar1 < 1) {
              operator_delete((undefined8 *)(local_90 + -0x18));
            }
          }
                    /* try { // try from 00940ca4 to 00a40d9b has its CatchHandler @ 00940c60 */
          if ((undefined8 *)(local_98 + -0x18) != &DAT_016128d0) {
            piVar10 = (int *)(local_98 + -8);
            do {
              iVar1 = *piVar10;
              cVar3 = '\x01';
              bVar4 = (bool)ExclusiveMonitorPass(piVar10,0x10);
              if (bVar4) {
                *piVar10 = iVar1 + -1;
                cVar3 = ExclusiveMonitorsStatus();
              }
            } while (cVar3 != '\0');
            if (iVar1 < 1) {
              operator_delete((undefined8 *)(local_98 + -0x18));
            }
          }
        }
        if (piVar7[1] == 0x40) {
          uVar6 = FishMaxSize(*piVar7);
          if (bVar2 == uVar6) {
            FUN_010ee814(local_78,"`9Perfect ",10);
          }
          else if ((int)uVar6 < (int)(uint)bVar2) {
                    /* catch() { ... } // from try @ 00940dd4 with catch @ 00940d9c */
            FUN_010ee814(local_78,"`9Massive ",10);
          }
          toString<int>((uint)bVar2);
                    /* try { // try from 00940dbc to 00a40dd3 has its CatchHandler @ 00940de4 */
          plVar8 = (long *)FUN_010ee814(&local_a8,&DAT_0111e585,6);
          local_a0 = *plVar8;
          *plVar8 = (long)&DAT_016128e8;
                    /* try { // try from 00940dd4 to 00a40df7 has its CatchHandler @ 00940d9c */
          FUN_010ee654(local_78,&local_a0);
                    /* catch() { ... } // from try @ 00940dbc with catch @ 00940de4 */
          if ((undefined8 *)(local_a0 + -0x18) != &DAT_016128d0) {
            piVar10 = (int *)(local_a0 + -8);
            do {
              iVar1 = *piVar10;
              cVar3 = '\x01';
              bVar4 = (bool)ExclusiveMonitorPass(piVar10,0x10);
              if (bVar4) {
                *piVar10 = iVar1 + -1;
                cVar3 = ExclusiveMonitorsStatus();
              }
            } while (cVar3 != '\0');
            if (iVar1 < 1) {
              operator_delete((undefined8 *)(local_a0 + -0x18));
            }
          }
                    /* catch() { ... } // from try @ 00940e30 with catch @ 00940df8 */
          if ((undefined8 *)(local_a8 + -0x18) != &DAT_016128d0) {
            piVar10 = (int *)(local_a8 + -8);
            do {
              iVar1 = *piVar10;
              cVar3 = '\x01';
              bVar4 = (bool)ExclusiveMonitorPass(piVar10,0x10);
              if (bVar4) {
                *piVar10 = iVar1 + -1;
                cVar3 = ExclusiveMonitorsStatus();
              }
                    /* try { // try from 00940f90 to 00a40fb7 has its CatchHandler @ 00940f90
                       catch() { ... } // from try @ 00940f90 with catch @ 00940f90
                       catch() { ... } // from try @ 00940ffc with catch @ 00940f90 */
            } while (cVar3 != '\0');
            if (iVar1 < 1) {
              operator_delete((undefined8 *)(local_a8 + -0x18));
            }
          }
        }
        else {
          FUN_010ee814(local_78,"`9Real Nice`` ",0xe);
        }
        ItemInfo::GetBaseName(SUB81(piVar7,0));
                    /* try { // try from 00940e18 to 00a40e2f has its CatchHandler @ 00940e48 */
        puVar9 = (undefined8 *)
                 FUN_010f03d0(&local_b0,0,local_78[0],*(undefined8 *)(local_78[0] + -0x18));
        *in_x8 = *puVar9;
                    /* try { // try from 00940e30 to 00a40e5b has its CatchHandler @ 00940df8 */
        *puVar9 = &DAT_016128e8;
        if ((undefined8 *)(local_b0 + -0x18) != &DAT_016128d0) {
          piVar7 = (int *)(local_b0 + -8);
          do {
            iVar1 = *piVar7;
            cVar3 = '\x01';
            bVar4 = (bool)ExclusiveMonitorPass(piVar7,0x10);
            if (bVar4) {
              *piVar7 = iVar1 + -1;
              cVar3 = ExclusiveMonitorsStatus();
            }
          } while (cVar3 != '\0');
          if (iVar1 < 1) {
            operator_delete((undefined8 *)(local_b0 + -0x18));
          }
        }
                    /* catch() { ... } // from try @ 00940e18 with catch @ 00940e48 */
        if ((undefined8 *)(local_78[0] + -0x18) != &DAT_016128d0) {
          piVar7 = (int *)(local_78[0] + -8);
          do {
            iVar1 = *piVar7;
            cVar3 = '\x01';
            bVar4 = (bool)ExclusiveMonitorPass(piVar7,0x10);
            if (bVar4) {
              *piVar7 = iVar1 + -1;
              cVar3 = ExclusiveMonitorsStatus();
            }
          } while (cVar3 != '\0');
          if (iVar1 < 1) {
                    /* try { // try from 00940fd0 to 00a40ffb has its CatchHandler @ 00941078 */
            operator_delete(local_78[0] + -0x18);
          }
        }
      }
    }
  }
                    /* try { // try from 00940e5c to 00a40e73 has its CatchHandler @ 00940e5c
                       catch() { ... } // from try @ 00940e5c with catch @ 00940e5c
                       catch() { ... } // from try @ 00940e7c with catch @ 00940e5c */
  if (lVar5 != local_58) {
                    /* WARNING: Subroutine does not return */
                    /* catch() { ... } // from try @ 00940fd0 with catch @ 00941078 */
    __stack_chk_fail();
  }
                    /* try { // try from 00940e74 to 00a40e7b has its CatchHandler @ 00940e8c */
  return;
}
