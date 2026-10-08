
/* WARNING: Removing unreachable block (ram,0x009a3c78) */
/* WARNING: Removing unreachable block (ram,0x009a3c14) */
/* WARNING: Removing unreachable block (ram,0x009a3c34) */
/* WARNING: Removing unreachable block (ram,0x009a3bf4) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* ConnectOnLogonAccepted(unsigned int, std::string, std::string) */

void ConnectOnLogonAccepted(int param_1,undefined8 param_2,undefined8 param_3)

{
  char cVar1;
  bool bVar2;
  long lVar3;
  int iVar4;
  long lVar5;
  undefined8 *puVar6;
  undefined8 uVar7;
  FileManager *pFVar8;
  uchar *puVar9;
  ItemInfoManager *this;
  TileSheetManager *this_00;
  long *plVar10;
  int *piVar11;
  undefined1 auStack_88 [8];
  long local_80;
  long local_78;
  int local_6c;
  undefined1 auStack_68 [8];
  long local_60;
  long local_58;
  undefined1 auStack_50 [8];
  long local_48 [2];
  long local_38;

  lVar3 = ___stack_chk_guard;
  local_38 = ___stack_chk_guard;
  LogMsg("Processing connection...");
  FUN_010f16e8(&g_fileServerSite,param_2);
  FUN_010f16e8(&g_fileRootPath,param_3);
  lVar5 = GetApp();
  if (*(int *)(*(long *)(lVar5 + 0xe88) + 0x120) < 2) {
    uVar7 = GetApp();
    FUN_010edbf8(&local_60,"items.dat",auStack_68);
    App::GetCachedFileName(&local_58,uVar7,&local_60);
    if ((undefined8 *)(local_60 + -0x18) != &DAT_016128d0) {
      piVar11 = (int *)(local_60 + -8);
      do {
        iVar4 = *piVar11;
        cVar1 = '\x01';
        bVar2 = (bool)ExclusiveMonitorPass(piVar11,0x10);
        if (bVar2) {
          *piVar11 = iVar4 + -1;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
                    /* catch() { ... } // from try @ 009a3acc with catch @ 009a3c20 */
      if (iVar4 < 1) {
        operator_delete((undefined8 *)(local_60 + -0x18));
      }
    }
    pFVar8 = (FileManager *)GetFileManager();
    FUN_010f1568(&local_78,&local_58);
    puVar9 = (uchar *)FileManager::Get(pFVar8,&local_78,&local_6c,0,0);
    if ((undefined8 *)(local_78 + -0x18) != &DAT_016128d0) {
      piVar11 = (int *)(local_78 + -8);
      do {
        iVar4 = *piVar11;
        cVar1 = '\x01';
        bVar2 = (bool)ExclusiveMonitorPass(piVar11,0x10);
        if (bVar2) {
          *piVar11 = iVar4 + -1;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
      if (iVar4 < 1) {
        operator_delete((undefined8 *)(local_78 + -0x18));
      }
    }
    if (puVar9 == (uchar *)0x0) {
      iVar4 = 0;
    }
    else {
      iVar4 = HashString((char *)puVar9,local_6c);
    }
    if (iVar4 == param_1) {
      this = (ItemInfoManager *)GetItemInfoManager();
      ItemInfoManager::LoadFromMem(this,puVar9,true);
                    /* try { // try from 009a3acc to 00aa3ad7 has its CatchHandler @ 009a3c20 */
      ConnectCheckFileCache();
    }
    else {
                    /* try { // try from 009a3ad8 to 00aa3d27 has its CatchHandler @ 009a39f4 */
      FUN_010edbf8(&local_80,"action|refresh_item_data\n",auStack_88);
      lVar5 = GetApp();
      SendPacket(2,&local_80,*(undefined8 *)(*(long *)(lVar5 + 0xe88) + 0xe8));
      if ((undefined8 *)(local_80 + -0x18) != &DAT_016128d0) {
        piVar11 = (int *)(local_80 + -8);
        do {
          iVar4 = *piVar11;
          cVar1 = '\x01';
          bVar2 = (bool)ExclusiveMonitorPass(piVar11,0x10);
          if (bVar2) {
            *piVar11 = iVar4 + -1;
            cVar1 = ExclusiveMonitorsStatus();
          }
        } while (cVar1 != '\0');
        if (iVar4 < 1) {
          operator_delete((undefined8 *)(local_80 + -0x18));
        }
      }
      this_00 = (TileSheetManager *)GetTileSheetManager();
      TileSheetManager::UnloadAll(this_00);
      AvatarRenderObjectCache::Shutdown();
      plVar10 = (long *)GetAudioManager();
      (**(code **)(*plVar10 + 0x68))(plVar10,1,1,0,0,1);
    }
    if ((puVar9 != (uchar *)0x0) && (puVar9 != (uchar *)0x0)) {
      operator_delete__(puVar9);
    }
    puVar6 = (undefined8 *)(local_58 + -0x18);
    if (puVar6 == &DAT_016128d0) goto LAB_009a3b68;
    piVar11 = (int *)(local_58 + -8);
    do {
      iVar4 = *piVar11;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar11,0x10);
      if (bVar2) {
        *piVar11 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
  }
  else {
    FUN_010edbf8(local_48,&DAT_0112156c,auStack_50);
    lVar5 = GetApp();
    SendPacket(2,local_48,*(undefined8 *)(*(long *)(lVar5 + 0xe88) + 0xe8));
    puVar6 = (undefined8 *)(local_48[0] + -0x18);
    if (puVar6 == &DAT_016128d0) goto LAB_009a3b68;
                    /* try { // try from 009a39f4 to 00aa3acb has its CatchHandler @ 009a39f4
                       catch() { ... } // from try @ 009a39f4 with catch @ 009a39f4
                       catch() { ... } // from try @ 009a3ad8 with catch @ 009a39f4 */
    piVar11 = (int *)(local_48[0] + -8);
    do {
      iVar4 = *piVar11;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar11,0x10);
      if (bVar2) {
        *piVar11 = iVar4 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
  }
  if (iVar4 < 1) {
    operator_delete(puVar6);
  }
LAB_009a3b68:
  if (lVar3 == local_38) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
