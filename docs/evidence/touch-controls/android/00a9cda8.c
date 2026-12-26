/* NetAvatar::OnPressedPunchButton() */
void __thiscall NetAvatar::OnPressedPunchButton(NetAvatar *this)
{
  float fVar1;
  long lVar2;
  GameLogicComponent *pGVar3;
  long lVar4;
  ulong uVar5;
  WorldTileMap *pWVar6;
  Tile *pTVar7;
  NetAvatar *pNVar8;
  NetObjectManager *this_00;
  Tile *pTVar9;
  Tile *pTVar10;
  float fVar11;
  float fVar12;
  float fVar13;
  undefined4 local_a0;
  undefined4 local_9c;
  float local_98;
  float fStack_94;
  float local_90;
  float fStack_8c;
  float local_88;
  float fStack_84;
  float local_80;
  float fStack_7c;
  long local_78;
  lVar2 = ___stack_chk_guard;
  local_78 = ___stack_chk_guard;
  pGVar3 = (GameLogicComponent *)GetGameLogic();
  lVar4 = GameLogicComponent::GetLocalPlayer(pGVar3);
  if (lVar4 != 0) {
    pGVar3 = (GameLogicComponent *)GetGameLogic();
    lVar4 = GameLogicComponent::GetLocalPlayer(pGVar3);
    uVar5 = AvatarRenderData::CanPunchOrBuildNow((AvatarRenderData *)(lVar4 + 0x308));
    if ((uVar5 & 1) == 0) {
      pGVar3 = (GameLogicComponent *)GetGameLogic();
      lVar4 = GameLogicComponent::GetLocalPlayer(pGVar3);
      if (*(float *)(lVar4 + 0x1b90) + *(float *)(lVar4 + 0x1b9c) * -0.5 == 0.0) goto LAB_00a9d160;
    }
                    /* try { // try from 00a9ce34 to 00b9ce6b has its CatchHandler @ 00a9ce34
    if ((*(int *)(this + 0x180) == 0) && (((byte)this[0x1b9] >> 3 & 1) == 0)) {
      NetMoving::GetCollisionRectWorld();
      pWVar6 = (WorldTileMap *)GetTileMap();
      local_90 = local_88 + (local_80 - local_88) * 0.5;
                    /* try { // try from 00a9ce6c to 00b9ce7f has its CatchHandler @ 00a9cf04 */
      fStack_8c = fStack_84 + (fStack_7c - fStack_84) * 0.5;
      pTVar7 = (Tile *)WorldTileMap::GetTileAtWorldPos(pWVar6,&local_90);
      if (pTVar7 != (Tile *)0x0) {
                    /* try { // try from 00a9ce80 to 00b9ce8b has its CatchHandler @ 00a9cf0c */
        uVar5 = Tile::IsDoor(pTVar7);
                    /* try { // try from 00a9ce8c to 00b9cf7b has its CatchHandler @ 00a9ce34 */
        if (((uVar5 & 1) == 0) ||
           (lVar4 = GetItemInfoManager(),
           *(int *)(*(long *)(lVar4 + 8) + (ulong)*(ushort *)(pTVar7 + 4) * 0x198 + 4) == 0x2b)) {
          lVar4 = GetGameLogic();
          lVar4 = PlayerItems::GetItemByID((PlayerItems *)(lVar4 + 400),0x12);
          if (lVar4 != 0) {
            pGVar3 = (GameLogicComponent *)GetGameLogic();
            lVar4 = GameLogicComponent::GetLocalPlayer(pGVar3);
            if (*(int *)(lVar4 + 0x1d4) == 0x12) {
              pGVar3 = (GameLogicComponent *)GetGameLogic();
              pNVar8 = (NetAvatar *)GameLogicComponent::GetLocalPlayer(pGVar3);
              OnPunchStart(pNVar8,pTVar7);
            }
            else {
              if (((((byte)this[0x1ba] & 1) == 0) && (*(short *)(this + 0x286) == 0x1568)) &&
                 (*(short *)(this + 0x284) != 0x10c0)) {
                pGVar3 = (GameLogicComponent *)GetGameLogic();
                lVar4 = GameLogicComponent::GetLocalPlayer(pGVar3);
                if (*(float *)(lVar4 + 0x1b80) + *(float *)(lVar4 + 0x1b8c) * -0.5 != 0.0) {
                  pGVar3 = (GameLogicComponent *)GetGameLogic();
                  lVar4 = GameLogicComponent::GetLocalPlayer(pGVar3);
                  *(float *)(lVar4 + 0x1b80) = *(float *)(lVar4 + 0x1b8c) * 0.5 + 0.0;
                  *(float *)(lVar4 + 0x1b88) = *(float *)(lVar4 + 0x1b8c) + 0.0;
                  goto LAB_00a9d160;
                }
                if ((*(short *)(this + 0x286) == 0x1568) && (*(short *)(this + 0x284) != 0x10c0)) {
                  pGVar3 = (GameLogicComponent *)GetGameLogic();
                  lVar4 = GameLogicComponent::GetLocalPlayer(pGVar3);
                    /* try { // try from 00a9cfa4 to 00b9cfd7 has its CatchHandler @ 00a9cfa4
                  if (*(float *)(lVar4 + 0x1b80) + *(float *)(lVar4 + 0x1b8c) * -0.5 == 0.0) {
                    pGVar3 = (GameLogicComponent *)GetGameLogic();
                    lVar4 = GameLogicComponent::GetLocalPlayer(pGVar3);
                    if ((int)(*(float *)(lVar4 + 0x1b70) + *(float *)(lVar4 + 0x1b7c) * -0.5) == 0)
                    {
                      pGVar3 = (GameLogicComponent *)GetGameLogic();
                      lVar4 = GameLogicComponent::GetLocalPlayer(pGVar3);
                    /* try { // try from 00a9cfd8 to 00b9cfeb has its CatchHandler @ 00a9db4c */
                      *(float *)(lVar4 + 0x1b90) = *(float *)(lVar4 + 0x1b9c) * 0.5 + 1.0;
                    /* try { // try from 00a9cff0 to 00b9d02f has its CatchHandler @ 00a9da14 */
                      *(float *)(lVar4 + 0x1b98) = *(float *)(lVar4 + 0x1b9c) + 1.0;
                    }
                  }
                }
              }
              pTVar10 = (Tile *)0x0;
              fVar12 = 32.0;
              pTVar7 = (Tile *)0x0;
              while (pTVar9 = pTVar10, fVar12 < 96.0) {
                    /* try { // try from 00a9d050 to 00b9d063 has its CatchHandler @ 00a9db54 */
                fVar11 = *(float *)(this + 8);
                fVar13 = *(float *)(this + 0xc);
                fVar1 = -fVar12;
                if (this[0xd9] == (NetAvatar)0x0) {
                  fVar1 = fVar12;
                }
                    /* try { // try from 00a9d068 to 00b9d0a7 has its CatchHandler @ 00a9da54 */
                pWVar6 = (WorldTileMap *)GetTileMap();
                local_98 = fVar11 + fVar1;
                fStack_94 = fVar13 + 0.0;
                pTVar9 = (Tile *)WorldTileMap::GetTileAtWorldPos(pWVar6,&local_98);
                if ((pTVar9 != (Tile *)0x0) &&
                   (((*(uint *)(pTVar9 + 4) & 0xffff) != 0 ||
                    (pTVar10 = pTVar9, 0xffff < *(uint *)(pTVar9 + 4))))) {
                  pGVar3 = (GameLogicComponent *)GetGameLogic();
                  lVar4 = GameLogicComponent::GetLocalPlayer(pGVar3);
                    /* try { // try from 00a9d0c0 to 00b9d0d3 has its CatchHandler @ 00a9db5c */
                  if (*(float *)(lVar4 + 0x1b90) + *(float *)(lVar4 + 0x1b9c) * -0.5 == 0.0) {
                    pGVar3 = (GameLogicComponent *)GetGameLogic();
                    pNVar8 = (NetAvatar *)GameLogicComponent::GetLocalPlayer(pGVar3);
                    OnPunchStart(pNVar8,pTVar9);
                    /* try { // try from 00a9d150 to 00b9d163 has its CatchHandler @ 00a9db64 */
                    pGVar3 = (GameLogicComponent *)GetGameLogic();
                    GameLogicComponent::RequestTileChange(pGVar3,pTVar9,0x12);
                    goto LAB_00a9d160;
                  }
                  break;
                }
                fVar12 = fVar12 + 32.0;
                if (pTVar7 == (Tile *)0x0) {
                  this_00 = (NetObjectManager *)GetNetObjMgr();
                  pGVar3 = (GameLogicComponent *)GetGameLogic();
                  pNVar8 = (NetAvatar *)GameLogicComponent::GetLocalPlayer(pGVar3);
                  lVar4 = NetObjectManager::GetAvatarOnThisTile(this_00,pTVar9,pNVar8);
                  pTVar7 = (Tile *)0x0;
                  if (lVar4 != 0) {
                    pTVar7 = pTVar9;
                  }
                }
              }
              if (pTVar7 != (Tile *)0x0) {
                pTVar9 = pTVar7;
              }
              if (pTVar9 != (Tile *)0x0) {
                pGVar3 = (GameLogicComponent *)GetGameLogic();
                lVar4 = GameLogicComponent::GetLocalPlayer(pGVar3);
                    /* try { // try from 00a9d0f0 to 00b9d12f has its CatchHandler @ 00a9da8c */
                if (*(float *)(lVar4 + 0x1b90) + *(float *)(lVar4 + 0x1b9c) * -0.5 != 0.0) {
                  pGVar3 = (GameLogicComponent *)GetGameLogic();
                  lVar4 = GameLogicComponent::GetLocalPlayer(pGVar3);
                  Tile::GetCenterInWorldCoordinates();
                  *(undefined4 *)(lVar4 + 0x1624) = local_a0;
                  *(undefined4 *)(lVar4 + 0x1628) = local_9c;
                }
                pGVar3 = (GameLogicComponent *)GetGameLogic();
                pNVar8 = (NetAvatar *)GameLogicComponent::GetLocalPlayer(pGVar3);
                OnPunchStart(pNVar8,pTVar9);
              }
            }
          }
        }
        else {
          OnUseDoor(this,pTVar7,false);
        }
      }
    }
  }
LAB_00a9d160:
  if (lVar2 == local_78) {
                    /* try { // try from 00a9d180 to 00b9d1bf has its CatchHandler @ 00a9dacc */
    return;
  }
  __stack_chk_fail();
}