use super::*;

impl State {
    fn new_record(&mut self) -> ResultOf<u32> {
        Ok(self.owners.insert(Owner::Record(Vec::new())))
    }
    fn add_field(&mut self, id: u32, value: u32, owned: u32) -> ResultOf<u32> {
        let item = self.owners.item(value, owned);
        let Owner::Record(fields) = self.owners.get_mut(id) else {
            unreachable!()
        };
        fields.push(item);
        Ok(id)
    }
    fn copy_record(&mut self, id: u32) -> ResultOf<u32> {
        let copy = self.owners.get(id).copy_record();
        Ok(self.owners.insert(copy))
    }
    fn field(&mut self, id: u32, index: u32, borrowed: u32) -> ResultOf<u32> {
        let Owner::Record(fields) = self.owners.get_mut(id) else {
            unreachable!()
        };
        let field = &mut fields[index as usize];
        let value = if borrowed != 0 {
            field.copy_value()
        } else {
            std::mem::replace(field, Item::Scalar(0))
        };
        Ok(self.owners.publish(value))
    }
    fn new_sequence(&mut self, cap: u32, weight: u32, keyed: u32) -> ResultOf<u32> {
        let owner = if keyed == 0 {
            Owner::Sequence(self.store.sequence(cap as i32, weight as usize)?)
        } else {
            Owner::Map(self.store.sequence(cap as i32, weight as usize)?)
        };
        Ok(self.owners.insert(owner))
    }
    fn size(&mut self, id: u32, capacity: u32) -> ResultOf<u32> {
        let (len, cap) = match self.owners.get(id) {
            Owner::Sequence(s) => (s.items.len(), s.capacity),
            Owner::Map(s) => (s.items.len(), s.capacity),
            _ => unreachable!(),
        };
        Ok(if capacity == 0 { len } else { cap } as u32)
    }
    fn push_item(&mut self, id: u32, value: u32, owned: u32) -> ResultOf<u32> {
        let item = self.owners.item(value, owned);
        let Owner::Sequence(s) = self.owners.get_mut(id) else {
            unreachable!()
        };
        s.push(&mut self.store, item)?;
        Ok(0)
    }
    fn pop_item(&mut self, id: u32) -> ResultOf<u32> {
        let Owner::Sequence(s) = self.owners.get_mut(id) else {
            unreachable!()
        };
        let item = s.pop(&mut self.store)?;
        Ok(self.owners.publish(item))
    }
    fn at(&mut self, id: u32, index: u32) -> ResultOf<u32> {
        let Owner::Sequence(s) = self.owners.get(id) else {
            unreachable!()
        };
        let item = s.at(&mut self.store, index as i32)?.copy_value();
        Ok(self.owners.publish(item))
    }
    fn put_item(&mut self, id: u32, key: u32, value: u32, owned: u32) -> ResultOf<u32> {
        let Owner::Text(key) = self.owners.take(key) else {
            unreachable!()
        };
        let item = self.owners.item(value, owned);
        let Owner::Map(s) = self.owners.get_mut(id) else {
            unreachable!()
        };
        s.put(&mut self.store, key, item)?;
        Ok(0)
    }
    fn map_find(&mut self, id: u32, key: u32) -> ResultOf<u32> {
        let Owner::Text(key) = self.owners.take(key) else {
            unreachable!()
        };
        let Owner::Map(map) = self.owners.get(id) else {
            unreachable!()
        };
        let payload = map.lookup(&mut self.store, &key)?.map(Item::copy_value);
        let mut fields = vec![Item::Scalar(u32::from(payload.is_some()))];
        fields.extend(payload);
        Ok(self.owners.insert(Owner::Record(fields)))
    }
    fn map_read(&mut self, id: u32, key: u32, mode: u32) -> ResultOf<u32> {
        let Owner::Text(key) = self.owners.take(key) else {
            unreachable!()
        };
        let Owner::Map(map) = self.owners.get_mut(id) else {
            unreachable!()
        };
        let item = match mode {
            0 => return Ok((-(map.find(&mut self.store, &key)?.is_some() as i32)) as u32),
            1 => map.get(&mut self.store, &key)?.copy_value(),
            _ => map.remove(&mut self.store, &key)?,
        };
        Ok(self.owners.publish(item))
    }
    fn key_at(&mut self, id: u32, index: u32) -> ResultOf<u32> {
        let Owner::Map(map) = self.owners.get(id) else {
            unreachable!()
        };
        let key = &map.at(&mut self.store, index as i32)?.0;
        if self.meter_text {
            tasks::text(key.len())?;
        }
        let key = key.clone();
        Ok(self.owners.insert(Owner::Text(key)))
    }
}
helper!(kf_record_v1, new_record);
helper!(kf_add_field_v1, add_field, id, value, owned);
helper!(kf_copy_record_v1, copy_record, id);
helper!(kf_field_v1, field, id, index, borrowed);
helper!(kf_sequence_v1, new_sequence, cap, weight, keyed);
helper!(kf_size_v1, size, id, capacity);
helper!(kf_push_item_v1, push_item, id, value, owned);
helper!(kf_pop_item_v1, pop_item, id);
helper!(kf_at_v1, at, id, index);
helper!(kf_put_item_v1, put_item, id, key, value, owned);
helper!(kf_map_find_v1, map_find, id, key);
helper!(kf_map_read_v1, map_read, id, key, mode);
helper!(kf_key_at_v1, key_at, id, index);
