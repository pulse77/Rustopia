/* LevelTouchComponent::OnTouchStart(VariantList*) */
void __thiscall LevelTouchComponent::OnTouchStart(LevelTouchComponent *this,VariantList *param_1)
{
  undefined4 uVar1;
  int iVar2;
  char cVar3;
  bool bVar4;
  long lVar5;
  undefined1 *puVar6;
  uint uVar7;
  GameLogicComponent *pGVar8;
  long lVar9;
  BaseApp *this_00;
  Entity *pEVar10;
  Entity *pEVar11;
  NetObjectManager *pNVar12;
  undefined8 uVar13;
  long *plVar14;
  int *piVar15;
  code *pcVar16;
  VariantList *pVVar17;
  long lVar18;
  float fVar19;
  float fVar20;
  undefined4 local_410;
  undefined4 local_40c;
  undefined1 auStack_408 [8];
  undefined1 auStack_400 [8];
  long local_3f8;
  long local_3f0;
  long local_3e8;
  long local_3e0;
  undefined1 auStack_3d8 [8];
  long local_3d0;
  undefined4 local_3c8;
  undefined4 local_3c4;
  undefined4 local_3c0;
  undefined4 local_3bc;
  undefined1 auStack_3b8 [12];
  float local_3ac;
  float local_3a4;
  float local_3a0;
  float local_398;
  undefined1 auStack_390 [8];
  long local_388;
  undefined1 auStack_380 [8];
  long local_378 [2];
  undefined4 local_368 [4];
  undefined4 local_358;
  undefined1 *local_348;
  undefined8 uStack_340;
  undefined4 local_338 [4];
  undefined4 local_328;
  undefined1 *local_318;
  undefined8 uStack_310;
  VariantList aVStack_308 [48];
  Variant aVStack_2d8 [48];
  Variant aVStack_2a8 [48];
  Variant aVStack_278 [48];
  Variant aVStack_248 [48];
  Variant aVStack_218 [48];
  undefined **local_1e8;
  undefined **local_1e0 [7];
  undefined1 auStack_1a8 [16];
  long local_198;
  undefined **appuStack_190 [33];
  long local_88;
  lVar5 = ___stack_chk_guard;
  local_88 = ___stack_chk_guard;
  *(undefined4 *)(this + 0x98) = 0xffffffff;
  pGVar8 = (GameLogicComponent *)GetGameLogic();
  lVar9 = GameLogicComponent::GetLocalPlayer(pGVar8);
  if (lVar9 == 0) {
    if (lVar5 == local_88) {
      LogMsg("Can\'t touch yet");
      return;
    }
    goto LAB_00998408;
  }
  pGVar8 = (GameLogicComponent *)GetGameLogic();
  lVar9 = GameLogicComponent::GetLocalPlayer(pGVar8);
  if (*(int *)(lVar9 + 0x1b44) < 0) {
    this_00 = (BaseApp *)GetBaseApp();
    pVVar17 = param_1 + 0x60;
    if (*(int *)pVVar17 == 0) {
      *(undefined4 *)(param_1 + 0x60) = 5;
      *(undefined4 *)(param_1 + 0x70) = 0;
      if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
            **)(param_1 + 0x88) !=
          (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
           *)0x0) {
        boost::
        signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
        ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                       **)(param_1 + 0x88),pVVar17);
      }
    }
    lVar9 = BaseApp::GetTouch(this_00,*(int *)(param_1 + 0x70));
    pEVar10 = (Entity *)GetEntityRoot();
    FUN_010edbf8(local_378,"TouchLeft",auStack_380);
    pEVar10 = (Entity *)Entity::GetEntityByName(pEVar10,(string *)local_378);
    if ((undefined8 *)(local_378[0] + -0x18) != &DAT_016128d0) {
      piVar15 = (int *)(local_378[0] + -8);
      do {
        iVar2 = *piVar15;
        cVar3 = '\x01';
        bVar4 = (bool)ExclusiveMonitorPass(piVar15,0x10);
        if (bVar4) {
          *piVar15 = iVar2 + -1;
          cVar3 = ExclusiveMonitorsStatus();
        }
      } while (cVar3 != '\0');
      if (iVar2 < 1) {
        operator_delete((undefined8 *)(local_378[0] + -0x18));
      }
    }
    pEVar11 = (Entity *)GetEntityRoot();
    FUN_010edbf8(&local_388,"TouchRight",auStack_390);
    pEVar11 = (Entity *)Entity::GetEntityByName(pEVar11,(string *)&local_388);
    if ((undefined8 *)(local_388 + -0x18) != &DAT_016128d0) {
      piVar15 = (int *)(local_388 + -8);
      do {
        iVar2 = *piVar15;
        cVar3 = '\x01';
        bVar4 = (bool)ExclusiveMonitorPass(piVar15,0x10);
        if (bVar4) {
          *piVar15 = iVar2 + -1;
          cVar3 = ExclusiveMonitorsStatus();
        }
      } while (cVar3 != '\0');
      if (iVar2 < 1) {
        operator_delete((undefined8 *)(local_388 + -0x18));
      }
    }
    if ((pEVar10 == (Entity *)0x0) || (pEVar11 == (Entity *)0x0)) {
      fVar20 = *(float *)(lVar9 + 4);
      fVar19 = *(float *)(lVar9 + 8);
    }
    else {
      GetPos2DEntity(pEVar10);
      GetPos2DEntity(pEVar11);
      GetPos2DEntity(pEVar10);
      GetSize2DEntity(pEVar10);
      fVar20 = *(float *)(lVar9 + 4);
      fVar19 = *(float *)(lVar9 + 8);
      if ((((local_398 <= fVar20) && (fVar20 <= local_3a0)) ||
          ((fVar20 <= local_398 && (local_3a0 <= fVar20)))) &&
         (((local_3a4 <= fVar19 && (fVar19 <= local_3a4 + local_3ac)) ||
          ((fVar19 <= local_3a4 && (local_3a4 + local_3ac <= fVar19)))))) goto LAB_009981d8;
    }
    *(float *)(this + 0xac) = fVar20;
    *(float *)(this + 0xb0) = fVar19;
    lVar9 = GetGameLogic();
    iVar2 = *(int *)(lVar9 + 0x1d0);
    lVar9 = GetItemInfoManager();
    lVar18 = *(long *)(lVar9 + 8);
    pNVar12 = (NetObjectManager *)GetNetObjMgr();
    uVar13 = GetCamera();
    local_3c0 = *(undefined4 *)(this + 0xac);
    local_3bc = *(undefined4 *)(this + 0xb0);
    WorldCamera::ScreenToWorld(auStack_3b8,uVar13,&local_3c0);
    lVar9 = NetObjectManager::GetObjectByWorldPos(pNVar12,auStack_3b8);
    if (lVar9 != 0) {
      local_328 = *(undefined4 *)(lVar9 + 0x30);
      local_318 = &DAT_016128e8;
      uStack_310 = 0;
      local_338[0] = 9;
      puVar6 = &DAT_016128e8;
      if (*(int *)pVVar17 == 0) {
        *(undefined4 *)(param_1 + 0x60) = 5;
        *(undefined4 *)(param_1 + 0x70) = 0;
        puVar6 = local_318;
        if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
              **)(param_1 + 0x88) !=
            (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
             *)0x0) {
          local_318 = &DAT_016128e8;
          boost::
          signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
          ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                         **)(param_1 + 0x88),pVVar17);
          puVar6 = local_318;
        }
      }
      local_318 = puVar6;
      local_358 = *(undefined4 *)(param_1 + 0x70);
      local_348 = &DAT_016128e8;
      uStack_340 = 0;
      local_368[0] = 5;
      VariantList::VariantList(aVStack_308,local_338,local_368);
      Variant::~Variant((Variant *)local_368);
      Variant::~Variant((Variant *)local_338);
      lVar9 = GetGameLogic();
      boost::
      signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
      ::operator()((signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
                    *)(lVar9 + 0x98),aVStack_308);
      GetGameLogic();
      uVar7 = boost::signals::detail::signal_base_impl::empty();
      Variant::~Variant(aVStack_218);
      Variant::~Variant(aVStack_248);
      Variant::~Variant(aVStack_278);
      Variant::~Variant(aVStack_2a8);
      Variant::~Variant(aVStack_2d8);
      Variant::~Variant((Variant *)aVStack_308);
      if ((uVar7 & 1) == 0) goto LAB_009981d8;
    }
    if ((lVar18 + (long)iVar2 * 0x198 != 0) && (*(int *)(lVar18 + (long)iVar2 * 0x198 + 4) == 1)) {
      pNVar12 = (NetObjectManager *)GetNetObjMgr();
      local_3c8 = *(undefined4 *)(this + 0xac);
      local_3c4 = *(undefined4 *)(this + 0xb0);
      lVar9 = NetObjectManager::GetObjectByWrenchTouch(pNVar12,&local_3c8);
      if (lVar9 != 0) {
        pEVar10 = (Entity *)GetEntityRoot();
        FUN_010edbf8(&local_3d0,"GenericDialog",auStack_3d8);
        lVar18 = Entity::GetEntityByName(pEVar10,(string *)&local_3d0);
        if ((undefined8 *)(local_3d0 + -0x18) != &DAT_016128d0) {
          piVar15 = (int *)(local_3d0 + -8);
          do {
            iVar2 = *piVar15;
            cVar3 = '\x01';
            bVar4 = (bool)ExclusiveMonitorPass(piVar15,0x10);
            if (bVar4) {
              *piVar15 = iVar2 + -1;
              cVar3 = ExclusiveMonitorsStatus();
            }
          } while (cVar3 != '\0');
          if (iVar2 < 1) {
            operator_delete((undefined8 *)(local_3d0 + -0x18));
          }
        }
        if (lVar18 == 0) {
          uVar1 = *(undefined4 *)(lVar9 + 0x30);
          FUN_010d5604(&local_1e8,0x10);
          FUN_010cf86c(&local_1e8,uVar1);
          FUN_010d4544(&local_3f0,local_1e0);
          local_1e8 = &PTR_FUN_014792e8;
          appuStack_190[0] = &PTR_FUN_01479310;
          local_1e0[0] = &PTR_FUN_014a4540;
          if ((undefined8 *)(local_198 + -0x18) != &DAT_016128d0) {
            piVar15 = (int *)(local_198 + -8);
            do {
              iVar2 = *piVar15;
              cVar3 = '\x01';
              bVar4 = (bool)ExclusiveMonitorPass(piVar15,0x10);
              if (bVar4) {
                *piVar15 = iVar2 + -1;
                cVar3 = ExclusiveMonitorsStatus();
              }
            } while (cVar3 != '\0');
            if (iVar2 < 1) {
              operator_delete((undefined8 *)(local_198 + -0x18));
            }
          }
          local_1e0[0] = &PTR_FUN_01479760;
          FUN_010cac34(auStack_1a8);
          FUN_010b0588(appuStack_190);
          plVar14 = (long *)FUN_010f03d0(&local_3f0,0,"action|wrench\n|netid|",0x15);
          local_3e8 = *plVar14;
          *plVar14 = (long)&DAT_016128e8;
          plVar14 = (long *)FUN_010ee814(&local_3e8,"\n",1);
          local_3e0 = *plVar14;
          *plVar14 = (long)&DAT_016128e8;
          lVar9 = GetApp();
          SendPacket(2,&local_3e0,*(undefined8 *)(*(long *)(lVar9 + 0xe88) + 0xe8));
          if ((undefined8 *)(local_3e0 + -0x18) != &DAT_016128d0) {
            piVar15 = (int *)(local_3e0 + -8);
            do {
              iVar2 = *piVar15;
              cVar3 = '\x01';
              bVar4 = (bool)ExclusiveMonitorPass(piVar15,0x10);
              if (bVar4) {
                *piVar15 = iVar2 + -1;
                cVar3 = ExclusiveMonitorsStatus();
              }
            } while (cVar3 != '\0');
            if (iVar2 < 1) {
              operator_delete((undefined8 *)(local_3e0 + -0x18));
            }
          }
          if ((undefined8 *)(local_3e8 + -0x18) != &DAT_016128d0) {
            piVar15 = (int *)(local_3e8 + -8);
            do {
              iVar2 = *piVar15;
              cVar3 = '\x01';
              bVar4 = (bool)ExclusiveMonitorPass(piVar15,0x10);
              if (bVar4) {
                *piVar15 = iVar2 + -1;
                cVar3 = ExclusiveMonitorsStatus();
              }
            } while (cVar3 != '\0');
            if (iVar2 < 1) {
              operator_delete((undefined8 *)(local_3e8 + -0x18));
            }
          }
          if ((undefined8 *)(local_3f0 + -0x18) != &DAT_016128d0) {
            piVar15 = (int *)(local_3f0 + -8);
            do {
              iVar2 = *piVar15;
              cVar3 = '\x01';
              bVar4 = (bool)ExclusiveMonitorPass(piVar15,0x10);
              if (bVar4) {
                *piVar15 = iVar2 + -1;
                cVar3 = ExclusiveMonitorsStatus();
              }
            } while (cVar3 != '\0');
            if (iVar2 < 1) {
              operator_delete((undefined8 *)(local_3f0 + -0x18));
            }
          }
          plVar14 = (long *)GetAudioManager();
          pcVar16 = *(code **)(*plVar14 + 0x20);
          FUN_010edbf8(&local_3f8,"audio/tile_removed.wav",auStack_400);
          (*pcVar16)(plVar14,&local_3f8,0,0,1,0);
          if ((undefined8 *)(local_3f8 + -0x18) != &DAT_016128d0) {
            piVar15 = (int *)(local_3f8 + -8);
            do {
              iVar2 = *piVar15;
              cVar3 = '\x01';
              bVar4 = (bool)ExclusiveMonitorPass(piVar15,0x10);
              if (bVar4) {
                *piVar15 = iVar2 + -1;
                cVar3 = ExclusiveMonitorsStatus();
              }
            } while (cVar3 != '\0');
            if (iVar2 < 1) {
              operator_delete((undefined8 *)(local_3f8 + -0x18));
            }
          }
        }
        goto LAB_009981d8;
      }
    }
    this[0xa8] = (LevelTouchComponent)0x1;
    uVar13 = GetCamera();
    local_410 = *(undefined4 *)(this + 0xac);
    local_40c = *(undefined4 *)(this + 0xb0);
    WorldCamera::ScreenToWorld(auStack_408,uVar13,&local_410);
    HandleTouchAtWorldCoordinates(this,auStack_408,1);
  }
LAB_009981d8:
  if (lVar5 == local_88) {
    return;
  }
LAB_00998408:
  __stack_chk_fail();
}