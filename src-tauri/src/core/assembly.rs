#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::core::{EntityId, Transform};

#[allow(unexpected_cfgs)]
fn get_current_timestamp() -> u64 {
    #[cfg(feature = "chrono")]
    {
        chrono::Utc::now().timestamp_millis() as u64
    }
    #[cfg(not(feature = "chrono"))]
    {
        0u64
    }
}

fn quat_from_xyzw(rotation: [f64; 4]) -> nalgebra::UnitQuaternion<f64> {
    let n2 = rotation[0] * rotation[0]
        + rotation[1] * rotation[1]
        + rotation[2] * rotation[2]
        + rotation[3] * rotation[3];
    if !n2.is_finite() || n2 <= 0.0 {
        return nalgebra::UnitQuaternion::identity();
    }
    nalgebra::UnitQuaternion::from_quaternion(nalgebra::Quaternion::new(
        rotation[3],
        rotation[0],
        rotation[1],
        rotation[2],
    ))
}

pub fn compose_transform(parent: &Transform, local: &Transform) -> Transform {
    let parent_rot = quat_from_xyzw(parent.rotation);
    let local_rot = quat_from_xyzw(local.rotation);
    let world_rot = parent_rot * local_rot;
    let scaled_local = nalgebra::Vector3::new(
        local.position[0] * parent.scale[0],
        local.position[1] * parent.scale[1],
        local.position[2] * parent.scale[2],
    );
    let rotated_local = parent_rot * scaled_local;
    let q = world_rot.into_inner();
    Transform {
        position: [
            parent.position[0] + rotated_local.x,
            parent.position[1] + rotated_local.y,
            parent.position[2] + rotated_local.z,
        ],
        rotation: [q.coords.x, q.coords.y, q.coords.z, q.coords.w],
        scale: [
            parent.scale[0] * local.scale[0],
            parent.scale[1] * local.scale[1],
            parent.scale[2] * local.scale[2],
        ],
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssemblyComponent {
    pub id: EntityId,
    pub entity_id: Option<EntityId>,
    pub external_ref: Option<String>,
    pub name: String,
    pub transform: Transform,
    pub visible: bool,
    pub locked: bool,
    pub transform_overrides: TransformOverrides,
    pub is_reference: bool,
}

impl AssemblyComponent {
    pub fn new_entity_component(id: EntityId, entity_id: EntityId, name: String) -> Self {
        Self {
            id,
            entity_id: Some(entity_id),
            external_ref: None,
            name,
            transform: Transform::default(),
            visible: true,
            locked: false,
            transform_overrides: TransformOverrides::default(),
            is_reference: false,
        }
    }

    pub fn new_reference_component(id: EntityId, external_ref: String, name: String) -> Self {
        Self {
            id,
            entity_id: None,
            external_ref: Some(external_ref),
            name,
            transform: Transform::default(),
            visible: true,
            locked: false,
            transform_overrides: TransformOverrides::default(),
            is_reference: true,
        }
    }

    pub fn get_effective_transform(&self, base_transform: &Transform) -> Transform {
        self.transform_overrides.apply(base_transform)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TransformOverrides {
    pub position_override: bool,
    pub rotation_override: bool,
    pub scale_override: bool,
    pub position: [f64; 3],
    pub rotation: [f64; 4],
    pub scale: [f64; 3],
}

impl Default for TransformOverrides {
    fn default() -> Self {
        Self {
            position_override: false,
            rotation_override: false,
            scale_override: false,
            position: [0.0; 3],
            rotation: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0; 3],
        }
    }
}

impl TransformOverrides {
    pub fn has_overrides(&self) -> bool {
        self.position_override || self.rotation_override || self.scale_override
    }

    pub fn apply(&self, base_transform: &Transform) -> Transform {
        Transform {
            position: if self.position_override {
                self.position
            } else {
                base_transform.position
            },
            rotation: if self.rotation_override {
                self.rotation
            } else {
                base_transform.rotation
            },
            scale: if self.scale_override {
                self.scale
            } else {
                base_transform.scale
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssemblyLayerOverride {
    pub component_id: EntityId,
    pub layer_id: EntityId,
    pub visible: bool,
    pub locked: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComponentTransform {
    pub id: EntityId,
    pub parent_id: Option<EntityId>,
    pub local_transform: Transform,
    pub global_transform: Transform,
    pub is_absolute: bool,
}

impl ComponentTransform {
    pub fn new(id: EntityId, parent_id: Option<EntityId>) -> Self {
        Self {
            id,
            parent_id,
            local_transform: Transform::default(),
            global_transform: Transform::default(),
            is_absolute: false,
        }
    }

    pub fn update_global(&mut self, parent_global: Option<&Transform>) {
        match parent_global {
            Some(parent) => {
                self.global_transform = self.compute_global_transform(parent);
            }
            None => {
                self.global_transform = self.local_transform;
            }
        }
    }

    fn compute_global_transform(&self, parent_global: &Transform) -> Transform {
        compose_transform(parent_global, &self.local_transform)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComponentReference {
    pub component_id: EntityId,
    pub entity_id: Option<EntityId>,
    pub external_path: Option<String>,
    pub created_at: u64,
    pub modified_at: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssemblyMetadata {
    pub name: String,
    pub description: Option<String>,
    pub visible: bool,
    pub locked: bool,
    pub created_at: u64,
    pub modified_at: u64,
    pub version: u32,
}

impl Default for AssemblyMetadata {
    #[allow(unexpected_cfgs)]
    fn default() -> Self {
        #[cfg(feature = "chrono")]
        let now = chrono::Utc::now().timestamp_millis() as u64;
        #[cfg(not(feature = "chrono"))]
        let now = 0u64;

        Self {
            name: "New Assembly".to_string(),
            description: None,
            visible: true,
            locked: false,
            created_at: now,
            modified_at: now,
            version: 1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Assembly {
    pub id: EntityId,
    pub metadata: AssemblyMetadata,
    pub components: BTreeMap<EntityId, AssemblyComponent>,
    pub component_transforms: BTreeMap<EntityId, ComponentTransform>,
    pub component_references: Vec<ComponentReference>,
    pub layer_overrides: BTreeMap<EntityId, AssemblyLayerOverride>,
    pub is_root: bool,
}

impl Assembly {
    pub fn new(id: EntityId, name: String) -> Self {
        let now = get_current_timestamp();

        let mut metadata = AssemblyMetadata::default();
        metadata.name = name;
        metadata.created_at = now;
        metadata.modified_at = now;

        Self {
            id,
            metadata,
            components: BTreeMap::new(),
            component_transforms: BTreeMap::new(),
            component_references: Vec::new(),
            layer_overrides: BTreeMap::new(),
            is_root: true,
        }
    }

    pub fn add_component(&mut self, component: AssemblyComponent) -> Result<(), String> {
        if self.components.contains_key(&component.id) {
            return Err("Component with this ID already exists".to_string());
        }
        self.components.insert(component.id, component);
        self.metadata.modified_at = get_current_timestamp();
        Ok(())
    }

    pub fn add_entity_component(
        &mut self,
        entity_id: EntityId,
        name: String,
    ) -> Result<EntityId, String> {
        let component_id = EntityId::new();
        let component = AssemblyComponent::new_entity_component(component_id, entity_id, name);
        self.add_component(component)?;
        Ok(component_id)
    }

    pub fn add_reference_component(
        &mut self,
        external_ref: String,
        name: String,
    ) -> Result<EntityId, String> {
        let component_id = EntityId::new();
        let component =
            AssemblyComponent::new_reference_component(component_id, external_ref, name);
        self.add_component(component)?;
        Ok(component_id)
    }

    pub fn set_component_transform(
        &mut self,
        component_id: EntityId,
        transform: Transform,
    ) -> Result<(), String> {
        if let Some(component) = self.components.get_mut(&component_id) {
            component.transform = transform;
            self.metadata.modified_at = get_current_timestamp();
            Ok(())
        } else {
            Err("Component not found".to_string())
        }
    }

    pub fn set_component_overrides(
        &mut self,
        component_id: EntityId,
        overrides: TransformOverrides,
    ) -> Result<(), String> {
        if let Some(component) = self.components.get_mut(&component_id) {
            component.transform_overrides = overrides;
            self.metadata.modified_at = get_current_timestamp();
            Ok(())
        } else {
            Err("Component not found".to_string())
        }
    }

    pub fn remove_component(&mut self, component_id: EntityId) -> Result<(), String> {
        if self.components.remove(&component_id).is_some() {
            self.component_transforms.remove(&component_id);
            self.layer_overrides.remove(&component_id);
            self.metadata.modified_at = get_current_timestamp();
            Ok(())
        } else {
            Err("Component not found".to_string())
        }
    }

    pub fn explode(&mut self, offset: [f64; 3]) -> Vec<(EntityId, Transform)> {
        let component_ids: Vec<EntityId> = self.components.keys().copied().collect();
        let mut current_worlds: Vec<(EntityId, Transform)> =
            Vec::with_capacity(component_ids.len());
        for id in component_ids {
            let current = match self.world_transform(id) {
                Ok(world) => world,
                Err(_) => self
                    .components
                    .get(&id)
                    .map(|c| c.transform)
                    .unwrap_or_default(),
            };
            current_worlds.push((id, current));
        }
        let mut moved: Vec<(EntityId, Transform)> = Vec::with_capacity(current_worlds.len());
        for (id, current) in current_worlds {
            let mut target = current;
            target.position[0] += offset[0];
            target.position[1] += offset[1];
            target.position[2] += offset[2];
            if let Some(node) = self.component_transforms.get_mut(&id) {
                node.parent_id = None;
                node.local_transform = target;
                node.global_transform = target;
            }
            if let Some(component) = self.components.get_mut(&id) {
                component.transform = target;
            }
            moved.push((id, target));
        }
        self.metadata.modified_at = get_current_timestamp();
        moved
    }

    pub fn update_transforms(&mut self) {
        let order = self.transform_node_preorder();
        let mut globals: BTreeMap<EntityId, Transform> = BTreeMap::new();
        for id in order {
            let local = self
                .component_transforms
                .get(&id)
                .map(|node| node.local_transform)
                .unwrap_or_default();
            let global = match self.hierarchy_parent_of(id) {
                Some(parent) => match globals.get(&parent) {
                    Some(parent_global) => compose_transform(parent_global, &local),
                    None => local,
                },
                None => local,
            };
            globals.insert(id, global);
        }
        for (id, node) in self.component_transforms.iter_mut() {
            if let Some(global) = globals.get(id) {
                node.global_transform = *global;
            }
        }
        self.metadata.modified_at = get_current_timestamp();
    }

    pub fn component_count(&self) -> usize {
        self.components.len()
    }

    pub fn children_of(&self, component_id: EntityId) -> Vec<EntityId> {
        self.component_transforms
            .values()
            .filter(|node| node.parent_id == Some(component_id))
            .map(|node| node.id)
            .collect()
    }

    pub fn set_parent(
        &mut self,
        child: EntityId,
        new_parent: impl Into<Option<EntityId>>,
    ) -> Result<(), String> {
        let new_parent = new_parent.into();
        if !self.components.contains_key(&child) {
            return Err("Component not found".to_string());
        }
        if let Some(parent) = new_parent {
            if !self.components.contains_key(&parent) {
                return Err("Parent component not found".to_string());
            }
            if parent == child {
                return Err("Cannot set a component as its own parent".to_string());
            }
            let mut visited = BTreeSet::new();
            let mut cursor = Some(parent);
            while let Some(ancestor) = cursor {
                if !visited.insert(ancestor) {
                    break;
                }
                if ancestor == child {
                    return Err("Reparenting would create a cycle".to_string());
                }
                cursor = self.hierarchy_parent_of(ancestor);
            }
        }
        let node = self
            .component_transforms
            .entry(child)
            .or_insert_with(|| ComponentTransform::new(child, None));
        node.parent_id = new_parent;
        self.metadata.modified_at = get_current_timestamp();
        Ok(())
    }

    pub fn world_transform(&self, component_id: EntityId) -> Result<Transform, String> {
        if !self.components.contains_key(&component_id)
            && !self.component_transforms.contains_key(&component_id)
        {
            return Err("Component not found".to_string());
        }
        let mut chain = Vec::new();
        let mut visited = BTreeSet::new();
        let mut cursor = Some(component_id);
        while let Some(id) = cursor {
            if !visited.insert(id) {
                return Err("Transform hierarchy contains a cycle".to_string());
            }
            chain.push(id);
            cursor = self.hierarchy_parent_of(id);
        }
        chain.reverse();
        let mut world = Transform::default();
        for id in chain {
            world = compose_transform(&world, &self.effective_local_transform(id));
        }
        Ok(world)
    }

    pub fn rename_component(&mut self, component_id: EntityId, name: String) -> Result<(), String> {
        match self.components.get_mut(&component_id) {
            Some(component) => {
                component.name = name;
                self.metadata.modified_at = get_current_timestamp();
                Ok(())
            }
            None => Err("Component not found".to_string()),
        }
    }

    pub fn duplicate_component(&mut self, component_id: EntityId) -> Result<EntityId, String> {
        let mut copy = self
            .components
            .get(&component_id)
            .cloned()
            .ok_or_else(|| "Component not found".to_string())?;
        copy.id = EntityId::new();
        copy.name = format!("{} (copy)", copy.name);
        let new_id = copy.id;
        self.components.insert(new_id, copy);
        if let Some(node) = self.component_transforms.get(&component_id).cloned() {
            let mut copied_node = node;
            copied_node.id = new_id;
            self.component_transforms.insert(new_id, copied_node);
        }
        self.metadata.modified_at = get_current_timestamp();
        Ok(new_id)
    }

    pub fn walk_preorder(&self) -> Vec<EntityId> {
        let mut order = self.transform_node_preorder();
        for id in self.components.keys() {
            if !self.component_transforms.contains_key(id) {
                order.push(*id);
            }
        }
        order
    }

    pub fn set_component_visibility(
        &mut self,
        component_id: EntityId,
        visible: bool,
    ) -> Result<(), String> {
        if let Some(component) = self.components.get_mut(&component_id) {
            component.visible = visible;
            self.metadata.modified_at = get_current_timestamp();
            Ok(())
        } else {
            Err("Component not found".to_string())
        }
    }

    pub fn set_component_lock(
        &mut self,
        component_id: EntityId,
        locked: bool,
    ) -> Result<(), String> {
        if let Some(component) = self.components.get_mut(&component_id) {
            component.locked = locked;
            self.metadata.modified_at = get_current_timestamp();
            Ok(())
        } else {
            Err("Component not found".to_string())
        }
    }

    pub fn get_visible_components(&self) -> Vec<&AssemblyComponent> {
        self.components.values().filter(|c| c.visible).collect()
    }

    pub fn get_locked_components(&self) -> Vec<&AssemblyComponent> {
        self.components.values().filter(|c| c.locked).collect()
    }

    fn hierarchy_parent_of(&self, id: EntityId) -> Option<EntityId> {
        self.component_transforms
            .get(&id)
            .and_then(|node| node.parent_id)
    }

    fn effective_local_transform(&self, id: EntityId) -> Transform {
        if let Some(node) = self.component_transforms.get(&id) {
            node.local_transform
        } else if let Some(component) = self.components.get(&id) {
            component.transform
        } else {
            Transform::default()
        }
    }

    fn transform_node_preorder(&self) -> Vec<EntityId> {
        let mut parents: BTreeMap<EntityId, Option<EntityId>> = BTreeMap::new();
        for (id, node) in &self.component_transforms {
            parents.insert(*id, node.parent_id);
        }
        let mut children: BTreeMap<EntityId, Vec<EntityId>> = BTreeMap::new();
        for (id, parent) in &parents {
            if let Some(parent_id) = parent {
                if parents.contains_key(parent_id) {
                    children.entry(*parent_id).or_default().push(*id);
                }
            }
        }
        let roots: Vec<EntityId> = parents
            .iter()
            .filter_map(|(id, parent)| match parent {
                None => Some(*id),
                Some(parent_id) if parents.contains_key(parent_id) => None,
                Some(_) => Some(*id),
            })
            .collect();
        let mut order: Vec<EntityId> = Vec::with_capacity(parents.len());
        let mut visited: BTreeSet<EntityId> = BTreeSet::new();
        for root in roots {
            let mut stack = vec![root];
            while let Some(id) = stack.pop() {
                if !visited.insert(id) {
                    continue;
                }
                order.push(id);
                if let Some(kids) = children.get(&id) {
                    for kid in kids.iter().rev() {
                        if !visited.contains(kid) {
                            stack.push(*kid);
                        }
                    }
                }
            }
        }
        for id in parents.keys() {
            if !visited.contains(id) {
                order.push(*id);
            }
        }
        order
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOL: f64 = 1e-9;

    fn fid(n: u64) -> EntityId {
        EntityId::parse(&format!("00000000-0000-0000-0000-{n:012}")).expect("valid test id")
    }

    fn component(id: u64, name: &str) -> AssemblyComponent {
        AssemblyComponent::new_entity_component(fid(id), fid(id + 500), name.to_string())
    }

    fn node(id: u64, parent: Option<u64>) -> ComponentTransform {
        ComponentTransform::new(fid(id), parent.map(fid))
    }

    fn assert_slice_close(actual: &[f64], expected: &[f64], context: &str) {
        assert_eq!(actual.len(), expected.len(), "{context}");
        for (i, (a, e)) in actual.iter().zip(expected.iter()).enumerate() {
            assert!((a - e).abs() < TOL, "{context}: [{i}] {a} vs {e}");
        }
    }

    fn assert_quat_close(actual: [f64; 4], expected: [f64; 4], context: &str) {
        let direct = (0..4)
            .map(|i| (actual[i] - expected[i]).abs())
            .fold(0.0f64, f64::max);
        let negated = (0..4)
            .map(|i| (actual[i] + expected[i]).abs())
            .fold(0.0f64, f64::max);
        assert!(
            direct.min(negated) < TOL,
            "{context}: {actual:?} vs {expected:?} (q and -q both accepted)"
        );
    }

    fn quarter_turn_z() -> Transform {
        Transform::from_axis_angle([0.0, 0.0, 1.0], std::f64::consts::FRAC_PI_2)
    }

    #[test]
    fn compose_translation_adds_parent_position() {
        let parent = Transform::at(10.0, 20.0, 30.0);
        let local = Transform::at(1.0, 2.0, 3.0);
        let world = compose_transform(&parent, &local);
        assert_slice_close(&world.position, &[11.0, 22.0, 33.0], "translation");
    }

    #[test]
    fn compose_two_90deg_z_rotations_equal_180deg() {
        let parent = quarter_turn_z();
        let local = quarter_turn_z();
        let world = compose_transform(&parent, &local);
        assert_quat_close(world.rotation, [0.0, 0.0, 1.0, 0.0], "two quarter turns");
        assert_slice_close(
            &world.transform_point([1.0, 0.0, 0.0]),
            &[-1.0, 0.0, 0.0],
            "180deg rotates +x to -x",
        );
    }

    #[test]
    fn compose_scale_multiplies_componentwise() {
        let mut parent = Transform::default();
        parent.scale = [2.0, 3.0, 4.0];
        let mut local = Transform::default();
        local.scale = [10.0, 0.5, 1.0];
        let world = compose_transform(&parent, &local);
        assert_slice_close(&world.scale, &[20.0, 1.5, 4.0], "scale product");
    }

    #[test]
    fn compose_position_applies_parent_scale_then_rotation() {
        let mut parent = quarter_turn_z();
        parent.position = [10.0, 0.0, 0.0];
        parent.scale = [2.0, 1.0, 1.0];
        let mut local = Transform::default();
        local.position = [1.0, 0.0, 0.0];
        let world = compose_transform(&parent, &local);
        assert_slice_close(
            &world.position,
            &[10.0, 2.0, 0.0],
            "scale then rotate then translate",
        );
    }

    #[test]
    fn component_transform_update_global_matches_composition() {
        let mut node = ComponentTransform::new(fid(7), None);
        node.parent_id = Some(fid(6));
        node.local_transform = Transform::at(1.0, 2.0, 3.0);
        let parent_global = Transform::at(10.0, 20.0, 30.0);
        node.update_global(Some(&parent_global));
        assert_slice_close(
            &node.global_transform.position,
            &[11.0, 22.0, 33.0],
            "global position",
        );
        node.update_global(None);
        assert_eq!(
            node.global_transform, node.local_transform,
            "root copies local"
        );
    }

    #[test]
    fn zero_quaternion_degrades_to_identity_instead_of_nan() {
        let parent = Transform::default();
        let mut local = Transform::default();
        local.rotation = [0.0, 0.0, 0.0, 0.0];
        local.scale = [2.0, 2.0, 2.0];
        let world = compose_transform(&parent, &local);
        assert!(
            world.rotation.iter().all(|v| v.is_finite()),
            "finite rotation"
        );
        assert_quat_close(world.rotation, [0.0, 0.0, 0.0, 1.0], "identity fallback");
        assert_slice_close(&world.scale, &[2.0, 2.0, 2.0], "scale still composes");
    }

    fn hierarchy_fixture() -> Assembly {
        let mut asm = Assembly::new(fid(1), "fixture".to_string());
        for (id, name) in [(10u64, "root"), (11, "mid"), (12, "leaf")] {
            asm.components.insert(fid(id), component(id, name));
        }
        let mut root_node = node(10, None);
        root_node.local_transform = quarter_turn_z();
        root_node.local_transform.position = [100.0, 0.0, 0.0];
        let mut mid_node = node(11, Some(10));
        mid_node.local_transform = Transform::at(1.0, 0.0, 0.0);
        let mut leaf_node = node(12, Some(11));
        leaf_node.local_transform = quarter_turn_z();
        leaf_node.local_transform.position = [1.0, 0.0, 0.0];
        asm.component_transforms.insert(fid(10), root_node);
        asm.component_transforms.insert(fid(11), mid_node);
        asm.component_transforms.insert(fid(12), leaf_node);
        asm
    }

    #[test]
    fn world_transform_recomputes_whole_chain() {
        let asm = hierarchy_fixture();
        let leaf_world = asm.world_transform(fid(12)).expect("leaf exists");
        assert_slice_close(&leaf_world.position, &[100.0, 2.0, 0.0], "chained position");
        assert_quat_close(
            leaf_world.rotation,
            [0.0, 0.0, 1.0, 0.0],
            "chained rotation",
        );
        let root_world = asm.world_transform(fid(10)).expect("root exists");
        assert_slice_close(&root_world.position, &[100.0, 0.0, 0.0], "root position");
        assert!(asm.world_transform(fid(999)).is_err(), "unknown id errors");
    }

    #[test]
    fn update_transforms_propagates_in_hierarchy_order() {
        let mut asm = hierarchy_fixture();
        asm.update_transforms();
        let leaf = &asm.component_transforms[&fid(12)];
        assert_slice_close(
            &leaf.global_transform.position,
            &[100.0, 2.0, 0.0],
            "leaf global",
        );
        assert_quat_close(
            leaf.global_transform.rotation,
            [0.0, 0.0, 1.0, 0.0],
            "leaf rotation",
        );
        let mid = &asm.component_transforms[&fid(11)];
        assert_slice_close(
            &mid.global_transform.position,
            &[100.0, 1.0, 0.0],
            "mid global",
        );
    }

    #[test]
    fn set_parent_rejects_cycles_and_self_parenting() {
        let mut asm = Assembly::new(fid(1), "cycles".to_string());
        for id in [10u64, 11, 12] {
            asm.components.insert(fid(id), component(id, "c"));
        }
        asm.set_parent(fid(11), fid(10))
            .expect("attach 11 under 10");
        asm.set_parent(fid(12), fid(11))
            .expect("attach 12 under 11");

        let cycle = asm.set_parent(fid(10), fid(12));
        assert!(cycle.is_err(), "grandparent reparent must be rejected");
        let self_parent = asm.set_parent(fid(10), fid(10));
        assert!(self_parent.is_err(), "self-parenting must be rejected");
        let unknown = asm.set_parent(fid(10), fid(99));
        assert!(unknown.is_err(), "unknown parent must be rejected");

        assert_eq!(
            asm.component_transforms.get(&fid(10)).map(|n| n.parent_id),
            None,
            "failed reparenting leaves the graph untouched"
        );
        assert_eq!(asm.children_of(fid(10)), vec![fid(11)], "graph unchanged");
    }

    #[test]
    fn children_of_lists_direct_children_sorted() {
        let mut asm = Assembly::new(fid(1), "children".to_string());
        for id in [10u64, 11, 12, 13] {
            asm.components.insert(fid(id), component(id, "c"));
            asm.component_transforms.insert(fid(id), node(id, None));
        }
        asm.set_parent(fid(12), fid(10)).expect("12 under 10");
        asm.set_parent(fid(11), fid(10)).expect("11 under 10");
        asm.set_parent(fid(13), fid(12)).expect("13 under 12");

        assert_eq!(asm.children_of(fid(10)), vec![fid(11), fid(12)]);
        assert_eq!(asm.children_of(fid(12)), vec![fid(13)]);
        assert!(
            asm.children_of(fid(13)).is_empty(),
            "leaves have no children"
        );
        assert!(
            asm.children_of(fid(77)).is_empty(),
            "unknown ids yield no children"
        );

        asm.set_parent(fid(12), None).expect("detach 12");
        assert_eq!(
            asm.children_of(fid(10)),
            vec![fid(11)],
            "detached child is gone"
        );
        assert_eq!(
            asm.component_transforms.get(&fid(12)).map(|n| n.parent_id),
            Some(None),
            "detached node becomes a root"
        );
    }

    #[test]
    fn walk_preorder_is_depth_first_roots_first() {
        let mut asm = Assembly::new(fid(1), "walk".to_string());
        for (id, parent) in [
            (20u64, None),
            (21, Some(20u64)),
            (23, Some(20u64)),
            (22, Some(21u64)),
            (30, None),
        ] {
            asm.components.insert(fid(id), component(id, "c"));
            asm.component_transforms.insert(fid(id), node(id, parent));
        }
        assert_eq!(
            asm.walk_preorder(),
            vec![fid(20), fid(21), fid(22), fid(23), fid(30)],
            "root, its subtree depth-first, then the sibling root"
        );
    }

    #[test]
    fn walk_preorder_appends_components_without_hierarchy_nodes() {
        let mut asm = Assembly::new(fid(1), "orphans".to_string());
        asm.components.insert(fid(40), component(40, "orphan"));
        asm.components.insert(fid(41), component(41, "attached"));
        asm.component_transforms.insert(fid(41), node(41, None));
        assert_eq!(asm.walk_preorder(), vec![fid(41), fid(40)]);
    }

    #[test]
    fn duplicate_component_makes_named_copy_under_same_parent() {
        let mut asm = Assembly::new(fid(1), "dup".to_string());
        for id in [10u64, 11] {
            asm.components.insert(fid(id), component(id, "bracket"));
            asm.component_transforms.insert(fid(id), node(id, None));
        }
        asm.set_parent(fid(11), fid(10)).expect("11 under 10");

        let copy_id = asm
            .duplicate_component(fid(11))
            .expect("duplicate succeeds");
        assert_ne!(copy_id, fid(11), "copy gets a fresh id");
        assert_eq!(asm.component_count(), 3);
        let copy = &asm.components[&copy_id];
        assert_eq!(
            copy.name, "bracket (copy)",
            "copy name carries the (copy) suffix"
        );
        let copy_node = &asm.component_transforms[&copy_id];
        assert_eq!(copy_node.parent_id, Some(fid(10)), "copy shares the parent");
        assert_eq!(
            copy_node.local_transform,
            asm.component_transforms[&fid(11)].local_transform
        );
        assert!(
            asm.duplicate_component(fid(99)).is_err(),
            "unknown id errors"
        );
    }

    #[test]
    fn rename_component_updates_display_name() {
        let mut asm = Assembly::new(fid(1), "rename".to_string());
        asm.components.insert(fid(10), component(10, "old"));
        asm.rename_component(fid(10), "new".to_string())
            .expect("rename succeeds");
        assert_eq!(asm.components[&fid(10)].name, "new");
        assert!(asm.rename_component(fid(77), "nope".to_string()).is_err());
    }

    #[test]
    fn explode_offsets_every_component_from_its_global_and_flattens() {
        let mut asm = Assembly::new(fid(1), "explode".to_string());
        asm.components.insert(fid(10), component(10, "parent"));
        asm.components.insert(fid(11), component(11, "child"));
        asm.component_transforms.insert(fid(10), node(10, None));
        let mut child_node = node(11, Some(10));
        child_node.local_transform = Transform::at(5.0, 0.0, 0.0);
        asm.component_transforms.insert(fid(11), child_node);
        asm.update_transforms();

        let moved = asm.explode([10.0, 20.0, 30.0]);
        assert_eq!(moved.len(), 2, "one pair per component");
        assert_eq!(moved[0].0, fid(10), "ascending component id order");
        assert_slice_close(
            &moved[0].1.position,
            &[10.0, 20.0, 30.0],
            "parent moved from its global",
        );
        assert_eq!(moved[1].0, fid(11));
        assert_slice_close(
            &moved[1].1.position,
            &[15.0, 20.0, 30.0],
            "child moved from its global",
        );

        let child_node = &asm.component_transforms[&fid(11)];
        assert_eq!(child_node.parent_id, None, "explode flattens the hierarchy");
        assert_slice_close(
            &child_node.local_transform.position,
            &[15.0, 20.0, 30.0],
            "local equals moved world",
        );
        asm.update_transforms();
        assert_slice_close(
            &asm.component_transforms[&fid(11)].global_transform.position,
            &[15.0, 20.0, 30.0],
            "flattened layout survives a transform refresh",
        );
    }

    #[test]
    fn component_count_tracks_components_map() {
        let mut asm = Assembly::new(fid(1), "count".to_string());
        assert_eq!(asm.component_count(), 0);
        asm.components.insert(fid(10), component(10, "a"));
        asm.components.insert(fid(11), component(11, "b"));
        assert_eq!(asm.component_count(), 2);
        asm.remove_component(fid(10)).expect("remove succeeds");
        assert_eq!(asm.component_count(), 1);
    }

    #[test]
    fn assembly_round_trips_through_json() {
        let mut asm = hierarchy_fixture();
        asm.component_references.push(ComponentReference {
            component_id: fid(12),
            entity_id: None,
            external_path: Some("./part.step".to_string()),
            created_at: 0,
            modified_at: 0,
        });
        asm.layer_overrides.insert(
            fid(12),
            AssemblyLayerOverride {
                component_id: fid(12),
                layer_id: fid(2),
                visible: false,
                locked: true,
            },
        );
        let json = serde_json::to_string(&asm).expect("serializes");
        let parsed: Assembly = serde_json::from_str(&json).expect("deserializes");
        assert_eq!(parsed, asm, "full assembly round-trips losslessly");
    }
}
